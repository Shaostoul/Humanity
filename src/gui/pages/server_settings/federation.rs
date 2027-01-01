//! Server Settings > Linked servers (rebuilt 2026-10-22 on the server's action registry,
//! `federation.*`, src/relay/admin/federation.rs; first built v0.722 on chat commands): the other
//! servers this one is linked with, which channels they share, how much each is trusted,
//! whether a link is open now and when each was last heard from; add, trust, pause, resume,
//! look again and remove one, and share a channel. Linking by key, for a server without an address of its
//! own, is for experts. The website's Server settings page has the same panel
//! (web/pages/server-settings-console.js).
//!
//! Every action answers with the whole view, so the panel always draws what the server holds
//! after the change, never a guess.

use egui::RichText;
use serde_json::{json, Value};

use super::admin_api::{run_action, server_base, span_words, time_ago};
use super::{numbers, settings_draft};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::ask_first::{self, Ask};
use crate::gui::widgets::Hint as _;
use crate::gui::GuiState;
use humanity_core::i18n::{t, tf, tn};

/// A trust tier in words.
fn tier_words(tier: i64) -> &'static str {
    match tier {
        3 => t("server_settings.federation.tier_3"),
        2 => t("server_settings.federation.tier_2"),
        1 => t("server_settings.federation.tier_1"),
        _ => t("server_settings.federation.tier_0"),
    }
}

/// How a peer is doing, in words: paused, linked for how long, or its last status and when it
/// was last heard from.
pub(crate) fn peer_state_words(p: &Value) -> String {
    // An admin's pause (the peer left out of federation), never the link's automatic hold-back.
    if p["paused"] == true {
        return t("server_settings.federation.paused_by_admin").into();
    }
    // `last_seen` moves on every status change and, while a link is up, on every message from the
    // peer: "last heard" while linked, "since" for the status it has otherwise.
    // Each shape is a whole sentence of its own, so a translation can order its parts freely.
    let ago = p["last_seen"].as_i64().map(time_ago);
    if p["linked"] == true {
        let span = p["linked_secs"].as_u64().map(span_words);
        return match (span, ago) {
            (Some(span), Some(ago)) => tf("server_settings.federation.linked_for_heard", &[("span", &span), ("ago", &ago)]),
            (Some(span), None) => tf("server_settings.federation.linked_for", &[("span", &span)]),
            (None, Some(ago)) => tf("server_settings.federation.linked_heard", &[("ago", &ago)]),
            (None, None) => t("server_settings.federation.linked").to_string(),
        };
    }
    // The relay's own word for the link; one this app has no words for is shown as it came.
    let status = match p["status"].as_str() {
        Some("online") => t("server_settings.federation.status_online"),
        Some("unreachable") => t("server_settings.federation.status_unreachable"),
        None | Some("unknown") => t("server_settings.federation.status_unknown"),
        Some(other) => other,
    };
    let low_trust = p["trust_tier"].as_i64().unwrap_or(0) < 2;
    match (ago, low_trust) {
        (Some(ago), true) => tf("server_settings.federation.not_linked_since_low_trust", &[("status", &status), ("ago", &ago)]),
        (Some(ago), false) => tf("server_settings.federation.not_linked_since", &[("status", &status), ("ago", &ago)]),
        (None, true) => tf("server_settings.federation.not_linked_low_trust", &[("status", &status)]),
        (None, false) => tf("server_settings.federation.not_linked", &[("status", &status)]),
    }
}

/// The link's own state in words (the `link` object, `federation_log::peer_view`): how its
/// messages flow (normally, slowed, or held back automatically for sending too fast, which is not
/// an admin's pause), how often it was held back, what was missed or set aside, and how far this
/// server has read the peer's log. None when the peer has no link state (no key yet).
pub(crate) fn link_words(p: &Value) -> Option<String> {
    let flow = p.get("link")?.get("flow").filter(|f| f.is_object())?;
    let mut parts = vec![match flow["state"].as_str() {
        Some("paused") => t("server_settings.federation.flow_paused").to_string(),
        Some("slowed") => t("server_settings.federation.flow_slowed").to_string(),
        _ => t("server_settings.federation.flow_normal").to_string(),
    }];
    let n = |k: &str| i64::try_from(flow[k].as_u64().unwrap_or(0)).unwrap_or(i64::MAX);
    if n("pauses") > 0 {
        parts.push(tn("server_settings.federation.held_back", n("pauses"), &[]));
    }
    if n("missed") > 0 {
        parts.push(tn("server_settings.federation.messages_missed", n("missed"), &[]));
    }
    if n("set_aside") > 0 {
        parts.push(tf("server_settings.federation.set_aside", &[("n", &n("set_aside"))]));
    }
    if let Some(seq) = p["link"]["cursor"]["seq"].as_u64() {
        parts.push(tf("server_settings.federation.read_log", &[("seq", &seq)]));
    }
    Some(tf("server_settings.federation.link_line", &[("parts", &parts.join(t("common.long_list_separator")))]))
}

/// Ask for the linked servers once per connection: this part shows them, and Channels says with whom its
/// shared rooms are shared.
pub(crate) fn ask_once(state: &mut GuiState) {
    let c = &state.servers.admin_console;
    if c.federation.is_none() && c.federation_status.1.is_empty() && server_base(state).is_some() {
        state.servers.admin_console.federation_status = (true, t("common.loading").into());
        run_action(state, "federation.list", json!({}), None);
    }
}

/// The servers linked with this one, how far each is trusted, which channels they share, and adding another.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::glossary_note(ui, theme, "server_settings.federation.intro");
    ui.add_space(theme.spacing_md);
    ask_once(state);
    let mut to_run: Vec<(&'static str, Value)> = Vec::new();
    let view = state.servers.admin_console.federation.clone().unwrap_or_default();
    let peers = view["peers"].as_array().map_or(&[][..], Vec::as_slice);
    widgets::subsection_label(ui, theme, t("server_settings.federation.peers_title"));
    if peers.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.federation.no_peers"));
    }
    for (i, p) in peers.iter().enumerate() {
        let ground = if i % 2 == 0 { theme.list_row_bg() } else { theme.list_row_alt_bg() };
        egui::Frame::NONE.fill(ground).inner_margin(theme.spacing_sm).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.push_id(i, |ui| peer(ui, theme, state, p, &mut to_run));
        });
    }
    ui.add_space(theme.spacing_lg);
    add_by_address(ui, theme, state, &mut to_run);

    // Which channels they share: the same switch each channel has (channels.rs), all in one place.
    let channels = view["channels"].as_array().map_or(&[][..], Vec::as_slice);
    if !channels.is_empty() {
        ui.add_space(theme.spacing_lg);
        widgets::subsection_label(ui, theme, t("server_settings.federation.channels_title"));
        ui.horizontal_wrapped(|ui| {
            for c in channels {
                let id = c["id"].as_str().unwrap_or("").to_string();
                let mut on = c["federated"] == true;
                let can = c["can_federate"] != false;
                let hint = if can { "server_settings.federation.channel_hint" } else { "server_settings.federation.channel_local_hint" };
                let name = c["name"].as_str().unwrap_or(&id);
                let changed = ui.add_enabled(can || on, egui::Checkbox::new(&mut on, format!("#{name}"))).hint(hint).changed();
                if changed {
                    to_run.push(("federation.channel", json!({ "channel": id, "federated": on })));
                }
            }
        });
    }
    ui.add_space(theme.spacing_lg);

    // The channel that always stays here (v0.1132), saved as it is turned.
    if let Some(now) = state.servers.server_settings.as_ref().map(|s| s.local_channel_enabled) {
        let words = ["server_settings.federation.local_room", "server_settings.federation.local_room_hint", "server_settings.federation.local_room_on", "server_settings.federation.local_room_off"];
        if numbers::switch(ui, theme, words, now) {
            keep_a_channel_here(state, !now);
        }
    }
    for (action, inputs) in to_run {
        run_action(state, action, inputs, None);
    }
    answered(ui, theme, state);
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::secondary(t("server_settings.federation.connect")).hint("server_settings.federation.connect_hint").show(ui, theme) {
            run_action(state, "federation.connect", json!({}), None);
        }
        if widgets::Button::ghost(t("line_admin.refresh")).hint("server_settings.federation.refresh_hint").show(ui, theme) {
            run_action(state, "federation.list", json!({}), None);
        }
    });
}

/// Whether this server keeps a channel that is never shared.
fn keep_a_channel_here(state: &mut GuiState, keep: bool) {
    let Some(mut draft) = settings_draft::page_draft(state.servers.server_settings_draft.as_ref(), state.servers.server_settings.as_ref()) else { return };
    draft.local_channel_enabled = keep;
    state.servers.server_settings_draft = Some(draft);
    if !settings_draft::save(state, settings_draft::LOCAL_ROOM) {
        settings_draft::put_back(state, settings_draft::LOCAL_ROOM);
    }
}

/// What the server answered last, in a line of its own.
fn answered(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    let (ok, words) = &state.servers.admin_console.federation_status;
    if !words.is_empty() {
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(if *ok { theme.text_muted() } else { theme.danger() })).wrap());
    }
}

/// One linked server: its name and how the link is, how far it is trusted, and Pause and Remove.
fn peer(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, p: &Value, to_run: &mut Vec<(&'static str, Value)>) {
    let id = p["server_id"].as_str().unwrap_or("").to_string();
    let paused = p["paused"] == true;
    let name = p["name"].as_str().unwrap_or(&id);
    let small = |ui: &mut egui::Ui, words: String, ink: egui::Color32| {
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(ink)).wrap());
    };
    ui.horizontal_wrapped(|ui| {
        let (dot, _) = ui.allocate_exact_size(egui::Vec2::splat(theme.status_dot_size), egui::Sense::hover());
        let colour = if p["linked"] == true { theme.success() } else if paused { theme.warning() } else { theme.text_muted() };
        ui.painter().circle_filled(dot.center(), theme.status_dot_size / 2.0, colour);
        ui.label(RichText::new(name).size(theme.font_size_body).color(theme.text_primary()).strong());
        let where_words = if p["by_key"] == true { t("server_settings.federation.added_by_key").to_string() } else { p["url"].as_str().unwrap_or("").to_string() };
        small(ui, where_words, theme.text_secondary());
        if p["accord_compliant"] == true {
            small(ui, t("server_settings.federation.accord").to_string(), theme.success());
        }
    });
    small(ui, peer_state_words(p), if paused { theme.warning() } else { theme.text_secondary() });
    if let Some(words) = link_words(p) {
        small(ui, words, theme.text_muted());
    }
    ui.add_space(theme.spacing_xs);
    ui.horizontal_wrapped(|ui| {
        let tier = p["trust_tier"].as_i64().unwrap_or(0);
        let mut picked = tier;
        egui::ComboBox::from_id_salt("trust")
            .selected_text(tier_words(tier))
            .width((theme.font_size_body * 18.0).min(ui.available_width() - ui.spacing().item_spacing.x))
            .show_ui(ui, |ui| {
                for n in 0..=3 {
                    ui.selectable_value(&mut picked, n, tier_words(n)).hint("server_settings.federation.trust_hint");
                }
            })
            .response
            .hint("server_settings.federation.trust_hint");
        if picked != tier {
            to_run.push(("federation.trust", json!({ "server_id": id, "tier": picked.to_string() })));
        }
        if paused {
            if widgets::Button::secondary(t("server_settings.federation.resume")).hint("server_settings.federation.resume_hint").show(ui, theme) {
                to_run.push(("federation.resume", json!({ "server_id": id })));
            }
        } else {
            // One press takes it back, so it doesn't ask.
            if widgets::Button::secondary(t("server_settings.federation.pause")).hint("server_settings.federation.pause_hint").show(ui, theme) {
                to_run.push(("federation.pause", json!({ "server_id": id })));
            }
            if p["by_key"] != true && widgets::Button::ghost(t("server_settings.federation.recheck")).hint("server_settings.federation.recheck_hint").show(ui, theme) {
                to_run.push(("federation.recheck", json!({ "server_id": id })));
            }
        }
    });
    let (which, lost) = (format!("federation.remove:{id}"), tf("server_settings.federation.remove_sure", &[("name", &name)]));
    let ask = Ask { id: &which, button: t("server_settings.federation.remove"), hint: "server_settings.federation.remove_hint", lost: &lost, yes: t("server_settings.federation.remove_yes") };
    if ask_first::show(ui, theme, &mut state.servers.server_settings_confirm_action, ask) {
        to_run.push(("federation.remove", json!({ "server_id": id })));
    }
}

/// Link with a server that is on the internet: its address, a name for it, and Add.
fn add_by_address(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, to_run: &mut Vec<(&'static str, Value)>) {
    let connected = server_base(state).is_some();
    let c = &mut state.servers.admin_console;
    widgets::subsection_label(ui, theme, t("server_settings.federation.add_by_address"));
    widgets::body_hint(ui, theme, t("server_settings.federation.add_about"));
    ui.add_space(theme.spacing_xs);
    ui.horizontal_wrapped(|ui| {
        let wide = theme.font_size_body * 16.0;
        ui.add(egui::TextEdit::singleline(&mut c.fed_add_url).desired_width(wide).hint_text("https://server.example.com")).hint("server_settings.federation.url_hint"); // i18n-exempt: an address
        ui.add(egui::TextEdit::singleline(&mut c.fed_add_name).desired_width(wide / 2.0).hint_text(t("server_settings.federation.name_optional"))).hint("server_settings.federation.name_hint");
        let url = c.fed_add_url.trim().to_string();
        let ok = url.starts_with("http://") || url.starts_with("https://");
        if widgets::Button::primary(t("server_settings.federation.add")).disabled(!ok || !connected).hint("server_settings.federation.add_hint").show(ui, theme) {
            to_run.push(("federation.add", named(json!({ "url": url }), &c.fed_add_name)));
            c.fed_add_url.clear();
            c.fed_add_name.clear();
        }
    });
}

/// `inputs`, and the name when one was typed.
fn named(mut inputs: Value, name: &str) -> Value {
    if !name.trim().is_empty() {
        inputs["name"] = Value::String(name.trim().to_string());
    }
    inputs
}

/// For experts: linking two servers by key, for one that is behind a home router and has no address of its own.
pub(crate) fn draw_by_key(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ask_once(state);
    let connected = server_base(state).is_some();
    // This server's key, for another server's admin to add it by.
    let own = state.servers.admin_console.federation.as_ref().and_then(|v| v["own_key"].as_str()).filter(|k| !k.is_empty()).map(str::to_string);
    if let Some(key) = own {
        widgets::subsection_label(ui, theme, t("server_settings.federation.own_key"));
        widgets::body_hint(ui, theme, t("server_settings.federation.own_key_about"));
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{}...{}", humanity_core::text::prefix(&key, 12), humanity_core::text::suffix(&key, 6))).size(theme.font_size_small).color(theme.text_muted()).monospace());
            if widgets::Button::ghost(t("common.copy")).hint("server_settings.federation.copy_hint").show(ui, theme) {
                ui.ctx().copy_text(key);
            }
        });
        ui.add_space(theme.spacing_lg);
    }
    widgets::subsection_label(ui, theme, t("server_settings.federation.add_by_key"));
    widgets::body_hint(ui, theme, t("server_settings.federation.add_by_key_about"));
    ui.add_space(theme.spacing_xs);
    let mut pair = None;
    let c = &mut state.servers.admin_console;
    ui.horizontal_wrapped(|ui| {
        let wide = theme.font_size_body * 16.0;
        ui.add(egui::TextEdit::singleline(&mut c.fed_add_key).desired_width(wide).hint_text(t("server_settings.federation.key_placeholder"))).hint("server_settings.federation.key_hint");
        ui.add(egui::TextEdit::singleline(&mut c.fed_add_key_name).desired_width(wide / 2.0).hint_text(t("server_settings.federation.name_optional"))).hint("server_settings.federation.name_hint");
        let key = c.fed_add_key.trim().to_lowercase();
        let ok = crate::relay::handlers::federation::is_server_key(&key);
        if widgets::Button::primary(t("server_settings.federation.pair")).disabled(!ok || !connected).hint("server_settings.federation.pair_hint").show(ui, theme) {
            pair = Some(named(json!({ "key": key }), &c.fed_add_key_name));
            c.fed_add_key.clear();
            c.fed_add_key_name.clear();
        } else if !key.is_empty() && !ok {
            let words = tf("server_settings.federation.key_length", &[("n", &crate::relay::handlers::federation::SERVER_KEY_HEX_LEN)]);
            ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.warning())).wrap());
        }
    });
    if let Some(inputs) = pair {
        run_action(state, "federation.add_key", inputs, None);
    }
    answered(ui, theme, state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::screen_surface::find_text_in_shapes;

    fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1600.0, 900.0))),
            events,
            ..Default::default()
        };
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ui, theme, state)));
        })
    }

    fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, label: &str) {
        let out = frame(ctx, theme, state, Vec::new());
        let pos = find_text_in_shapes(&out.shapes, label).unwrap_or_else(|| panic!("{label} is drawn")).rect.center();
        let m = egui::Modifiers::default();
        frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    }

    /// THE PANEL CAN BE USED, not only seen: a linked server's row draws its state and the channels draw
    /// as boxes; Pause, which one press takes back, runs at once, and Remove asks first (offline here, so
    /// the panel says to connect first, which is the run reaching `run_action`).
    /// Seen red 2026-12-25 with the first press doing it.
    #[test]
    fn pause_runs_and_remove_asks_first() {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.servers.admin_console.federation = Some(json!({
            "peers": [{ "server_id": "https://a.example", "name": "Alpha", "url": "https://a.example", "trust_tier": 2,
                        "paused": false, "linked": true, "linked_secs": 7200, "status": "online" }],
            "channels": [{ "id": "global", "name": "global", "federated": true, "local_only": false, "can_federate": true }],
            "own_key": "ab".repeat(1952),
        }));
        state.servers.admin_console.federation_status = (true, "1 peer, 1 linked now.".into());
        frame(&ctx, &theme, &mut state, Vec::new());
        let out = frame(&ctx, &theme, &mut state, Vec::new());
        let linked = tf("server_settings.federation.linked_for", &[("span", &span_words(7200))]);
        assert!(find_text_in_shapes(&out.shapes, &linked).is_some(), "the peer's state is drawn");
        assert!(find_text_in_shapes(&out.shapes, "#global").is_some(), "the channel is a box");
        let connect_first = (false, t("server_settings.admin_api.connect_first").to_string());
        click(&ctx, &theme, &mut state, t("server_settings.federation.pause"));
        assert_eq!(state.servers.admin_console.federation_status, connect_first, "Pause reaches run_action");
        state.servers.admin_console.federation_status = (true, String::new());
        click(&ctx, &theme, &mut state, t("server_settings.federation.remove"));
        assert_eq!(state.servers.server_settings_confirm_action.as_deref(), Some("federation.remove:https://a.example"), "Remove asks first");
        assert_eq!(state.servers.admin_console.federation_status, (true, String::new()), "and has done nothing yet");
        click(&ctx, &theme, &mut state, t("server_settings.federation.remove_yes"));
        assert_eq!(state.servers.server_settings_confirm_action, None);
        assert_eq!(state.servers.admin_console.federation_status, connect_first, "the yes reaches run_action");
    }

    /// A peer's state reads as words: paused first, then linked and for how long, then why not.
    /// Seen red 2026-10-22 with the paused check after the linked one: "a paused peer says so".
    #[test]
    fn a_peers_state_reads_as_words() {
        assert_eq!(peer_state_words(&json!({ "paused": true, "linked": true })), t("server_settings.federation.paused_by_admin"), "a paused peer says so");
        // The link's automatic hold-back reads as that, never as the admin's pause.
        let link = json!({ "link": { "flow": { "state": "paused", "pauses": 2, "missed": 3, "set_aside": 0 }, "cursor": { "log": "x", "seq": 154 } } });
        let parts = [
            t("server_settings.federation.flow_paused").to_string(),
            tn("server_settings.federation.held_back", 2, &[]),
            tn("server_settings.federation.messages_missed", 3, &[]),
            tf("server_settings.federation.read_log", &[("seq", &154)]),
        ];
        assert_eq!(link_words(&link), Some(tf("server_settings.federation.link_line", &[("parts", &parts.join("; "))])));
        assert_eq!(link_words(&json!({ "link": null })), None, "no link state, no line");
        assert_eq!(
            peer_state_words(&json!({ "paused": false, "linked": true, "linked_secs": 7200 })),
            tf("server_settings.federation.linked_for", &[("span", &tf("server_settings.admin_api.hours", &[("n", &2)]))])
        );
        assert_eq!(
            peer_state_words(&json!({ "paused": false, "linked": false, "status": "unreachable", "trust_tier": 0 })),
            tf("server_settings.federation.not_linked_low_trust", &[("status", &"unreachable")])
        );
        // last_seen is the time of the last status change unless a link is up (seen on the real
        // relay 2026-10-23: "unreachable, last heard just now"): "since", not "last heard".
        let two_min_ago = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64 - 125_000;
        let two_min = tf("server_settings.admin_api.minutes_ago", &[("n", &2)]);
        assert_eq!(
            peer_state_words(&json!({ "paused": false, "linked": false, "status": "unreachable", "trust_tier": 2, "last_seen": two_min_ago })),
            tf("server_settings.federation.not_linked_since", &[("status", &"unreachable"), ("ago", &two_min)])
        );
    }
}
