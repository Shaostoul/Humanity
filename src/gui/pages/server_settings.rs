//! Server settings: everything a server has, one topic at a time (2026-12-25; docs/design/
//! server-settings-page.md). Reached from the cog of the server's row in the chat's list, and from the
//! pages that lead to one of its topics ([`contents::place`]).
//!
//! WHAT IS ON IT is data, data/gui/server_settings.json: headings, topics, and each topic's parts with who
//! they are for ([`topics`]). [`contents`] draws the list, the search and the topic; this file and its
//! modules draw the parts ([`PARTS`]).
//!
//! Until 2026-12-25 it was one column of some forty parts in three bands (everybody, moderators, admins)
//! and a Members tab. The operator: "It feels a bit overwhelming at the moment."
//!
//! WHAT A PRESS DOES: the server's own settings go as a `server_settings_update` of the topic's fields
//! ([`settings_draft`]); the rest are typed messages (`channel_update`, the action registry's) or the
//! chat's commands (`/link`, `/pin`), which the relay checks and does.

use egui::{Align, Layout, RichText, Vec2};

use crate::gui::pages::{fleet_ledger, game_admin, gameplay_rules_admin, world_clock_admin};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::ask_first::{self, Ask};
use crate::gui::widgets::Hint as _;
use crate::gui::{GuiPage, GuiState};
use crate::gui::areas::servers::StatusLine;
// Every word on this page comes from data/i18n/en.json by key (server_settings.page.*).
use humanity_core::i18n::{fill, t, t_marked, tf};
use numbers::Number;

/// What the page is made of, and who sees what: the data file.
pub(crate) mod topics;
/// The list of topics on the left, the search over it, and the topic on the right.
pub mod contents;
/// The server's settings as they are edited here, saved a topic at a time.
pub(crate) mod settings_draft;
/// The channels: a list, and the one chosen beside it.
pub mod channels;
/// The first page: how the server does, what needs somebody, and the commonest jobs.
pub mod overview;
/// What keeps the server safe, from outside and from inside.
pub mod security;
/// A press whose answer is said on this page.
pub mod doing;
/// Numbers an admin sets, as one form.
pub mod numbers;

/// Everybody here, and what can be done about the one picked.
pub mod members;
/// What each role may do.
pub mod roles;
/// Whether new people can join, and a code for one person.
mod joining;
/// Who can't write here, and who can't come in.
mod kept_out;
/// Emptying channels, freeing names nobody uses, deleting decided reports.
mod cleanup;

/// Reports the admins can check (step D, 2026-10-09): the Moderator section's Reports lists.
pub(crate) mod reports;
/// Held copies (hide and keep, 2026-11-20): what was hidden and kept, for admins; the owner's actions.
pub(crate) mod held;
/// The server's owner (2026-11-20): Claim ownership for everyone while there is none; the owner's
/// handover and successor; the successor and the owner log on Held copies.
pub(crate) mod owner;
/// Who runs this server (2026-11-30): what its owner said, for everyone, and the owner's form.
pub(crate) mod operator;
/// The server's books (2026-12-22, docs/design/money-page.md): the owner writes down what the server
/// costs and what comes in, and publishes it as the Money part of the Donate page.
pub(crate) mod books;
/// What the Donate page says giving goes to (2027-01-01): the owner's wishlist and monthly steps.
pub(crate) mod giving;

/// An admin erases another person's data (10i, 2026-10-10): the Members topic's "Erase their data",
/// its confirm and the server's receipt.
pub(crate) mod admin_erase;

/// Each role's upload limits, for experts (the Media follow-ups B1 to B5, 2026-10-11).
pub(crate) mod role_limits;

/// The admin console on the server's action registry (2026-10-22, docs/design/in-app-ops.md):
/// the requests and answers, Warnings, Linked servers, and Every action with the log.
pub(crate) mod admin_api;
pub(crate) mod alerts;
// The protection against attacks (2026-11-27, docs/design/flood-defense.md): the registry's `flood.*` actions.
pub(crate) mod flood;
// What an owner sets of the shared world (docs/design/flood-defense.md sections 15 and 17, and the homes on the ship):
// the registry's `line.*`, `traffic.*` and `homes.*` actions.
pub(crate) mod homes;
pub(crate) mod traffic;
pub(crate) mod all_servers;
pub(crate) mod world_line;
pub(crate) mod federation;
pub(crate) mod all_actions;
/// Continuous backup, under Backups (2026-10-22): how it does, trying whether it works, where the copies go,
/// and whose backups this server keeps.
pub(crate) mod continuous_backup;

/// Draws one part of a topic.
type Draw = fn(&mut egui::Ui, &Theme, &mut GuiState);

/// Every part, by its id in data/gui/server_settings.json (which says where it stands and who sees it), and
/// the server's settings it edits, saved by its topic's one Save.
const PARTS: &[(&str, Draw, &settings_draft::Fields)] = &[
    ("overview", overview::draw, &[]),
    ("security", security::draw, &[]),
    ("here", draw_here, &[]),
    ("devices", draw_devices, &[]),
    ("invite_link", draw_invite_link, &[]),
    ("friend_code", draw_friend_code, &[]),
    ("operator", |ui, theme, state| operator::draw(ui, theme, state, &current_user_role(state)), &[]),
    ("ownership", owner::draw_owner, &[]),
    ("pin", cleanup::draw_pin, &[]),
    ("channels", channels::draw, &[]),
    ("reports", |ui, theme, state| reports::draw(ui, theme, state, crate::net::roles::is_admin_role(&current_user_role(state))), &[]),
    ("reports_clear", cleanup::draw_reports_clear, &[]),
    ("held", held::draw, &[]),
    ("keep_rooms", draw_keep_rooms, settings_draft::KEEP_ROOMS),
    ("keep_mail", draw_keep_mail, settings_draft::KEEP_MAIL),
    ("keep_org_mail", draw_keep_org_mail, settings_draft::KEEP_ORG_MAIL),
    ("members", members::draw, &[]),
    ("roles", roles::draw, &[]),
    ("who_joins", joining::draw, &[]),
    ("invite_code", joining::draw_code, &[]),
    ("muted", kept_out::draw_muted, &[]),
    ("banned", kept_out::draw_banned, &[]),
    ("game_bans", kept_out::draw_game, &[]),
    ("homes", homes::draw, &[]),
    ("home_release", game_admin::draw_plot_release, &[]),
    ("line", world_line::draw, &[]),
    ("line_more", world_line::draw_more, &[]),
    ("game_rules", gameplay_rules_admin::draw, &[]),
    ("game_clock", world_clock_admin::draw, &[]),
    ("game_supply", fleet_ledger::draw_admin, &[]),
    ("name", draw_name, settings_draft::NAME),
    ("files", draw_files_space, settings_draft::FILES_SPACE),
    ("files_page", draw_files_pointer, &[]),
    ("flood_more", flood::draw_more, &[]),
    ("erased", draw_erased, settings_draft::ERASED),
    ("linked", federation::draw, &[]),
    ("linked_key", federation::draw_by_key, &[]),
    ("health", draw_system_health_admin, &[]),
    ("services", draw_services_admin, &[]),
    ("warnings", alerts::draw, &[]),
    ("backups", draw_backups_admin, &[]),
    ("continuous", continuous_backup::draw, &[]),
    ("continuous_more", continuous_backup::draw_more, &[]),
    ("traffic", traffic::draw, &[]),
    ("all_servers", all_servers::draw, &[]),
    ("books", |ui, theme, state| books::draw(ui, theme, state, &current_user_role(state)), &[]),
    ("giving", |ui, theme, state| giving::draw(ui, theme, state, &current_user_role(state)), &[]),
    ("cleanup", cleanup::draw, &[]),
    ("actions", all_actions::draw, &[]),
    ("map", |ui, theme, _| draw_admin_map(ui, theme), &[]),
];

/// Draw the part called `id`.
fn draw_part(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, id: &str) {
    if let Some((_, draw, _)) = PARTS.iter().find(|(part, ..)| *part == id) {
        draw(ui, theme, state);
    }
}

/// The settings the part called `id` edits, for its topic's Save.
fn form_fields(id: &str) -> &'static settings_draft::Fields {
    PARTS.iter().find(|(part, ..)| *part == id).map(|(_, _, fields)| *fields).unwrap_or_default()
}

/// Those, and the settings of the table that has a Save of its own: what the dot in the list of topics tells about.
fn fields_of(id: &str) -> &'static settings_draft::Fields {
    match id {
        "services" => settings_draft::SERVICES,
        _ => form_fields(id),
    }
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // The registry's answers, whatever topic asked for them and whichever is shown now.
    admin_api::drain(state, ctx);
    doing::answered(state);
    contents::draw(ctx, theme, state);
    // The Members topic's erase confirm (10i), a window over the page while it is open.
    admin_erase::draw_confirm(ctx, theme, state);
}

/// The line about the last thing done or refused, in the banner its writer chose (BUG-527: never
/// chosen from its words).
fn draw_status_banner(ui: &mut egui::Ui, theme: &Theme, status: &StatusLine) {
    widgets::alert(ui, theme, status.kind, &status.text);
}

// ── Header ──────────────────────────────────────────────────────────────────

/// The page's head: Back in the middle of the top, where a person looks for it on every page that has one
/// (the operator, 2026-05-08: "have the back to chat button at the top middle so the go back button is
/// always in a predictable place"), and which server this is, at its left where there is room.
fn draw_header(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let (name, address) = resolve_scope(state);
    let which = |ui: &mut egui::Ui| {
        ui.add(egui::Label::new(RichText::new(&name).size(theme.font_size_heading).color(theme.text_primary()).strong()).truncate());
        ui.add(egui::Label::new(RichText::new(&address).size(theme.font_size_small).color(theme.text_muted())).truncate());
    };
    // Three equal columns: the middle one is the middle.
    if ui.available_width() >= 3.0 * theme.font_size_body * 14.0 {
        ui.columns(3, |c| {
            which(&mut c[0]);
            draw_back(&mut c[1], theme, state);
        });
    } else {
        draw_back(ui, theme, state);
        which(ui);
    }
}

/// Back, in the middle of `ui`: Escape, for the mouse.
fn draw_back(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.vertical_centered(|ui| {
        if widgets::Button::secondary(t("server_settings.page.back")).hint("server_settings.page.back_hint").show(ui, theme) {
            // To the page this one was opened from (Escape's rule, gui/history.rs `back_out`), else to Chat.
            if !state.back_out() {
                state.go(GuiPage::Chat, crate::gui::How::Beside);
            }
            state.servers.server_settings_status.clear();
        }
    });
}

// ── You ─────────────────────────────────────────────────────────────────────

/// You on this server: what you are here, whether this app is connected, the server's address, your key; the ways to
/// your profile and to what tells you; and Disconnect.
fn draw_here(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    kv_row(ui, theme, t("server_settings.page.your_role"), roles::name_of(&state.chat.chat_roles, &current_user_role(state)));
    kv_row(ui, theme, t("server_settings.page.network_status"), state.chat.ws_status.clone());
    kv_row(ui, theme, t("server_settings.page.connected_server"), resolve_server_url(state));
    // The key people know you by (Dilithium3, docs/reference/cryptography.md). Its name is marked, so the pointer
    // over it shows what an identity is.
    kv_row_marked(ui, theme, t_marked("server_settings.page.your_identity"), short_key(&state.profile.profile_public_key));

    ui.add_space(theme.spacing_md);
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::secondary(t("server_settings.page.open_profile")).hint("server_settings.page.open_profile_hint").show(ui, theme) {
            // The Profile page IS the profile editor, so land there directly on the
            // Identity section. How::From, so Escape returns to ServerSettings.
            state.profile.active_profile_section = "identity".to_string();
            state.go(GuiPage::Profile, crate::gui::How::From);
        }
        if widgets::Button::secondary(t("server_settings.page.notification_prefs")).hint("server_settings.page.notification_prefs_hint").show(ui, theme) {
            state.go(GuiPage::Settings, crate::gui::How::From);
        }
    });

    ui.add_space(theme.spacing_md);
    ui.separator();
    ui.add_space(theme.spacing_sm);

    // Anyone can disconnect themselves. This page is always the server's: a group is left from its own cog in the
    // chat (BUG-247).
    if widgets::Button::danger(t("chat.disconnect_server")).hint("chat.disconnect_server_hint").show(ui, theme) {
        // The one Disconnect path (gui/connections.rs), shared with the Chat page.
        state.disconnect_active();
        state.go(GuiPage::Chat, crate::gui::How::Beside);
    }
}

/// Send a command of the chat's and say `done`; without a connection, that nothing was sent.
fn command(state: &mut GuiState, command: &str, done: &str) {
    let here = state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected());
    if here {
        send_slash(state, command);
    }
    state.servers.server_settings_status = if here { StatusLine::done(done) } else { StatusLine::problem(t("server_settings.channels.offline")) };
}

/// A name, and under it what it is for.
fn titled(ui: &mut egui::Ui, theme: &Theme, name: &str, about: &str) {
    widgets::subsection_label(ui, theme, name);
    widgets::body_hint(ui, theme, about);
    ui.add_space(theme.spacing_xs);
}

/// This server's address, to send to somebody.
fn draw_invite_link(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // Invite (everyone can copy it): this server's own chat address, as the server cog's Copy
    // invite link (chat/channel_link.rs). BUG-245: it was https://united-humanity.us/chat for
    // every server, and for a group https://united-humanity.us/chat/group/<id>, an address
    // neither app opens (a group's invite is its ticket, on the group's cog in the chat).
    let link = crate::gui::pages::chat::channel_link::invite_address(&state.servers.server_url);
    if let Some((invite_url, public)) = link {
        kv_row(ui, theme, t("chat.invite_link_label"), invite_url);
        if !public {
            widgets::body_hint(ui, theme, t("chat.invite_private"));
        }
        ui.add_space(theme.spacing_sm);
        if widgets::Button::primary(t("chat.copy_invite_link")).hint("chat.copy_invite_link_hint").show(ui, theme) {
            let url = state.servers.server_url.clone();
            crate::gui::pages::chat::channel_link::copy_invite_link(ui.ctx(), state, &url);
        }
    }
}

/// A code that makes somebody your friend, and using one of theirs. The server answers these, and what is under
/// [`draw_devices`], among your own messages in the chat, where only you see it.
fn draw_friend_code(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    titled(ui, theme, t("server_settings.codes.friend"), t("server_settings.codes.friend_about"));
    // The protected setup locks making a code as it locks using one: the code lets someone else start a friendship
    // without asking (engine/friend_code.rs).
    if widgets::Button::secondary(t("server_settings.codes.make")).hint("server_settings.codes.friend_hint").called(t("server_settings.codes.friend")).show(ui, theme)
        && crate::engine::friend_code::request_code(state)
    {
        state.servers.server_settings_status = StatusLine::done(t("server_settings.codes.in_chat"));
    }
    ui.add_space(theme.spacing_md);
    widgets::body_hint(ui, theme, t("server_settings.codes.use_about"));
    ui.horizontal_wrapped(|ui| {
        ui.add(egui::TextEdit::singleline(&mut state.servers.redeem_code_draft).desired_width(theme.font_size_body * 10.0).hint_text(t("server_settings.codes.use_box")))
            .hint("server_settings.codes.use_box_hint");
        let code = state.servers.redeem_code_draft.trim().to_string();
        if widgets::Button::secondary(t("server_settings.codes.use")).hint("server_settings.codes.use_hint").disabled(code.is_empty()).show(ui, theme) {
            // Step G: using one makes a friend, so the protected setup asks its PIN
            // first; a right PIN sends it (engine/protected.rs `perform`).
            if crate::engine::protected::allows(state, crate::net::protected::ProtectedAction::RedeemFriendCode(code.clone())) {
                command(state, &format!("/redeem {code}"), t("server_settings.codes.in_chat"));
            }
            state.servers.redeem_code_draft.clear();
        }
    });
}

/// Another phone or computer of yours, and taking one you lost off your name.
fn draw_devices(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    titled(ui, theme, t("server_settings.codes.device"), t("server_settings.codes.device_about"));
    if widgets::Button::secondary(t("server_settings.codes.make")).hint("server_settings.codes.device_hint").called(t("server_settings.codes.device")).show(ui, theme) {
        command(state, "/link", t("server_settings.codes.in_chat"));
    }
    ui.add_space(theme.spacing_xl);
    titled(ui, theme, t("server_settings.codes.lost"), t("server_settings.codes.lost_about"));
    ui.add(egui::TextEdit::singleline(&mut state.servers.revoke_key_draft).desired_width(theme.font_size_body * 14.0).hint_text(t("server_settings.codes.lost_box")))
        .hint("server_settings.codes.lost_box_hint");
    ui.add_space(theme.spacing_xs);
    let key = state.servers.revoke_key_draft.trim().to_string();
    ui.add_enabled_ui(key.len() >= 4, |ui| {
        let lost = tf("server_settings.codes.lost_sure", &[("key", &key)]);
        let ask = Ask { id: "revoke", button: t("server_settings.codes.lost_button"), hint: "server_settings.codes.lost_hint", lost: &lost, yes: t("server_settings.codes.lost_yes") };
        if ask_first::show(ui, theme, &mut state.servers.server_settings_confirm_action, ask) {
            command(state, &format!("/revoke {key}"), t("server_settings.codes.in_chat"));
            state.servers.revoke_key_draft.clear();
        }
    });
}

// ── Who is muted, who is banned ─────────────────────────────────────────────

/// Ask the server for a list of its own, over the chat's connection. False when there is none.
fn ask_for(state: &GuiState, list: &str) -> bool {
    let Some(client) = state.chat.ws_client.as_ref().filter(|c| c.is_connected()) else { return false };
    client.send(&serde_json::json!({ "type": list }).to_string());
    true
}

/// Who is muted, asked for once a connection, and again after somebody was muted here (doing.rs).
fn ask_who_is_muted(state: &mut GuiState) {
    if !state.chat.chat_muted_requested {
        state.chat.chat_muted_requested = ask_for(state, "muted_list_request");
    }
}

/// Who is banned, the same.
fn ask_who_is_banned(state: &mut GuiState) {
    if !state.chat.chat_banned_requested {
        state.chat.chat_banned_requested = ask_for(state, "banned_list_request");
    }
}

/// Who is kept out of the game, the same.
fn ask_who_is_out_of_the_game(state: &mut GuiState) {
    if !state.servers.game_bans_requested {
        state.servers.game_bans_requested = ask_for(state, "game_banned_list_request");
    }
}

// ── System health (v0.720) ──────────────────────────────────────────────────

/// Kick off a background fetch of the connected server's /health + /api/stats.
/// Worker thread + mpsc, same pattern as the Files page's shared-files fetch —
/// never blocks the UI thread.
fn spawn_system_health_fetch(state: &mut GuiState) {
    let base = state.servers.server_url.trim_end_matches('/').to_string();
    let (tx, rx) = std::sync::mpsc::channel();
    state.servers.system_health_rx = Some(rx);
    state.servers.system_health_status = t("common.loading").to_string();
    std::thread::spawn(move || {
        // The three ways a fetch fails, each shown under System health with the path and the error.
        let unreachable = |path: &str, e: &dyn std::fmt::Display| tf("server_settings.page.health_unreachable", &[("path", &path), ("error", &e.to_string())]);
        let unreadable = |path: &str, e: &dyn std::fmt::Display| tf("server_settings.page.health_unreadable", &[("path", &path), ("error", &e.to_string())]);
        let garbled = |path: &str, e: &dyn std::fmt::Display| tf("server_settings.page.health_garbled", &[("path", &path), ("error", &e.to_string())]);
        let fetch = || -> Result<crate::gui::SystemHealth, String> {
            let h_body = crate::net::http::get(&format!("{base}/health"))
                .call()
                .map_err(|e| unreachable("/health", &e))?
                .into_body().read_to_string()
                .map_err(|e| unreadable("/health", &e))?;
            let h: serde_json::Value = serde_json::from_str(&h_body)
                .map_err(|e| garbled("/health", &e))?;
            let s_body = crate::net::http::get(&format!("{base}/api/stats"))
                .call()
                .map_err(|e| unreachable("/api/stats", &e))?
                .into_body().read_to_string()
                .map_err(|e| unreadable("/api/stats", &e))?;
            let s: serde_json::Value = serde_json::from_str(&s_body)
                .map_err(|e| garbled("/api/stats", &e))?;
            let unknown = t("server_settings.page.health_unknown");
            Ok(crate::gui::SystemHealth {
                status: h.get("status").and_then(|v| v.as_str()).unwrap_or(unknown).to_string(),
                version: s.get("version").and_then(|v| v.as_str()).unwrap_or(unknown).to_string(),
                uptime_seconds: h.get("uptime_seconds").and_then(|v| v.as_u64()).unwrap_or(0),
                total_messages: s.get("total_messages").and_then(|v| v.as_u64()).unwrap_or(0),
                connected_peers: s.get("connected_peers").and_then(|v| v.as_u64()).unwrap_or(0),
            })
        };
        let _ = tx.send(fetch());
    });
}

/// "3d 4h 12m" style humanized uptime (the letters by key: a language writes its own).
fn humanize_uptime(secs: u64) -> String {
    let d = secs / 86_400;
    let h = (secs % 86_400) / 3_600;
    let m = (secs % 3_600) / 60;
    if d > 0 {
        tf("server_settings.page.uptime_days", &[("d", &d), ("h", &h), ("m", &m)])
    } else if h > 0 {
        tf("server_settings.page.uptime_hours", &[("h", &h), ("m", &m)])
    } else {
        tf("server_settings.page.uptime_minutes", &[("m", &m), ("s", &(secs % 60))])
    }
}

/// Read-only live health snapshot of the connected server — in-app ops
/// slice 1 native parity (docs/design/in-app-ops.md: "Health/system view",
/// the lowest-risk slice). Replaces SSHing the VPS to ask "is it up, which
/// build is it running". Auto-fetches on first view; Refresh re-polls.
fn draw_system_health_admin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // Drain a finished fetch.
    if let Some(rx) = &state.servers.system_health_rx {
        match rx.try_recv() {
            Ok(Ok(health)) => {
                state.servers.system_health = Some(health);
                state.servers.system_health_status.clear();
                state.servers.system_health_rx = None;
            }
            Ok(Err(e)) => {
                state.servers.system_health_status = e;
                state.servers.system_health_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                // Keep frames coming while the worker runs.
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                state.servers.system_health_status = t("server_settings.page.health_thread_died").to_string();
                state.servers.system_health_rx = None;
            }
        }
    }
    // First view: fetch automatically — but only while actually connected,
    // so opening Settings offline doesn't spawn a doomed request (Refresh
    // still works manually any time).
    let ws_connected = state.chat.ws_client.as_ref().map_or(false, |c| c.is_connected());
    if ws_connected
        && state.servers.system_health.is_none()
        && state.servers.system_health_rx.is_none()
        && state.servers.system_health_status.is_empty()
    {
        spawn_system_health_fetch(state);
    }

    widgets::subsection_label(ui, theme, t("server_settings.page.health_title"));
    widgets::body_hint(
        ui, theme,
        &tf("server_settings.page.health_intro", &[("server", &state.servers.server_url.trim_end_matches('/'))]),
    );
    ui.add_space(theme.spacing_xs);

    if let Some(h) = state.servers.system_health.clone() {
        egui::Grid::new("system_health_grid")
            .num_columns(2)
            .spacing([theme.spacing_xl, theme.spacing_xs])
            .show(ui, |ui| {
                let label = |ui: &mut egui::Ui, t: &str| {
                    ui.label(RichText::new(t).size(theme.font_size_small).color(theme.text_secondary()));
                };
                let value = |ui: &mut egui::Ui, t: &str, c: egui::Color32| {
                    ui.label(RichText::new(t).size(theme.font_size_body).color(c));
                };
                label(ui, t("server_settings.page.health_status"));
                // "ok" is the server's own word in its /health answer; this app says it in the reader's.
                let (status_txt, status_color) = if h.status == "ok" {
                    (t("server_settings.page.health_ok").to_string(), theme.success())
                } else {
                    (h.status.clone(), theme.danger())
                };
                value(ui, &status_txt, status_color);
                ui.end_row();
                label(ui, t("server_settings.page.health_build"));
                value(ui, &h.version, theme.text_primary());
                ui.end_row();
                label(ui, t("server_settings.page.health_uptime"));
                value(ui, &humanize_uptime(h.uptime_seconds), theme.text_primary());
                ui.end_row();
                label(ui, t("server_settings.page.health_messages"));
                value(ui, &h.total_messages.to_string(), theme.text_primary());
                ui.end_row();
                label(ui, t("server_settings.page.health_connected"));
                value(ui, &h.connected_peers.to_string(), theme.text_primary());
                ui.end_row();
            });
        ui.add_space(theme.spacing_xs);
    }
    if !state.servers.system_health_status.is_empty() {
        ui.label(
            RichText::new(&state.servers.system_health_status)
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        ui.add_space(theme.spacing_xs);
    }
    if widgets::Button::secondary(t("common.refresh"))
        .hint("server_settings.page.health_refresh_hint")
        .show(ui, theme)
    {
        spawn_system_health_fetch(state);
    }
}

// ── For admins ──────────────────────────────────────────────────────────────

/// The Files page keeps its own settings: one line, and the way there.
fn draw_files_pointer(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // Who sees it, its space, categories, suggestions and the meter moved there whole
    // (pages/files/admin.rs); "Open them" lands on the Media page with Admin selected.
    widgets::subsection_label(ui, theme, t("server_settings.page.files_title"));
    ui.horizontal_wrapped(|ui| {
        widgets::body_hint(ui, theme, crate::gui::pages::files::admin::pointer_line());
        if widgets::Button::secondary(t("server_settings.page.files_open")).hint("server_settings.page.files_open_hint").show(ui, theme) {
            crate::gui::pages::files::open_admin_tab(state);
        }
    });
}

/// The "Admin map": renders data/admin/ops_registry.json - every server-owner
/// action grouped by WHERE it lives (this app, chat command, config file, VPS
/// shell), so a first-time owner never has to wonder whether something needs
/// SSH. Read-only; the registry JSON is the source of truth
/// (docs/design/in-app-ops.md).
fn draw_admin_map(ui: &mut egui::Ui, theme: &Theme) {
    use crate::gui::ops_registry::{ops_registry, surface_label, SURFACE_ORDER};
    widgets::subsection_label(ui, theme, t("server_settings.page.map_title"));
    widgets::body_hint(ui, theme, t("server_settings.page.map_intro"));
    ui.add_space(theme.spacing_xs);

    let reg = ops_registry();
    for surface in SURFACE_ORDER {
        let acts: Vec<_> = reg.actions.iter().filter(|a| a.surface == surface).collect();
        if acts.is_empty() {
            continue;
        }
        let header = humanity_core::i18n::aside(surface_label(surface), acts.len());
        egui::CollapsingHeader::new(
            egui::RichText::new(header).size(theme.font_size_body).color(theme.text_primary()),
        )
        .id_salt(("admin_map", surface))
        .show(ui, |ui| {
            if let Some(hint) = reg.surfaces.get(surface) {
                widgets::body_hint(ui, theme, hint);
                ui.add_space(theme.spacing_xs);
            }
            for a in acts {
                ui.label(
                    egui::RichText::new(&a.name)
                        .size(theme.font_size_body)
                        .strong()
                        .color(theme.text_primary()),
                );
                ui.label(
                    egui::RichText::new(&a.what)
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
                ui.label(
                    egui::RichText::new(tf("server_settings.page.map_how", &[("how", &a.how)]))
                        .size(theme.font_size_small)
                        .color(theme.text_muted())
                        .italics(),
                );
                if let Some(also) = &a.also_available {
                    for alt in also {
                        ui.label(
                            egui::RichText::new(tf("server_settings.page.map_also", &[("alt", alt)]))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                    }
                }
                ui.add_space(theme.spacing_xs);
            }
        });
    }

    if !reg.planned.is_empty() {
        egui::CollapsingHeader::new(
            egui::RichText::new(tf("server_settings.page.map_planned", &[("n", &reg.planned.len())]))
                .size(theme.font_size_body)
                .color(theme.text_primary()),
        )
        .id_salt("admin_map_planned")
        .show(ui, |ui| {
            widgets::body_hint(ui, theme, t("server_settings.page.map_planned_intro"));
            ui.add_space(theme.spacing_xs);
            for p in &reg.planned {
                ui.label(
                    egui::RichText::new(format!("{} [{}]", p.name, p.effort))
                        .size(theme.font_size_body)
                        .strong()
                        .color(theme.text_primary()),
                );
                ui.label(
                    egui::RichText::new(tf("server_settings.page.map_today", &[("today", &p.today), ("planned", &p.proposal)]))
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
                ui.add_space(theme.spacing_xs);
            }
        });
    }

    if !reg.vps_only.is_empty() {
        egui::CollapsingHeader::new(
            egui::RichText::new(tf("server_settings.page.map_vps", &[("n", &reg.vps_only.len())]))
                .size(theme.font_size_body)
                .color(theme.text_primary()),
        )
        .id_salt("admin_map_vps")
        .show(ui, |ui| {
            widgets::body_hint(ui, theme, t("server_settings.page.map_vps_intro"));
            ui.add_space(theme.spacing_xs);
            for v in &reg.vps_only {
                ui.label(
                    egui::RichText::new(&v.name)
                        .size(theme.font_size_body)
                        .strong()
                        .color(theme.text_primary()),
                );
                ui.label(
                    egui::RichText::new(&v.reason)
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
                ui.add_space(theme.spacing_xs);
            }
        });
    }
}

/// The copies the server keeps beside itself, and "Back up now" (v0.938, in-app-ops gap #2). The button takes a live
/// VACUUM INTO snapshot server-side: it works on any host, no shell scripts. Going back to one stays work at the
/// server's own computer (SELF-HOSTING.md).
fn draw_backups_admin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // How many are kept comes from the relay's own constant, so this text and the pruning can never disagree.
    let kept = crate::relay::storage::backups::MANUAL_BACKUPS_KEPT;
    let intro = fill(t_marked("server_settings.page.backups_intro"), &[("kept", &kept)]);
    widgets::glossary_words(ui, theme, &intro, theme.font_size_small, theme.text_muted());
    ui.add_space(theme.spacing_sm);
    if !state.servers.backup_list_requested {
        state.servers.backup_list_requested = ask_for(state, "backup_list_request");
    }
    let offline = || StatusLine::problem(t("server_settings.channels.offline"));
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::primary(t("server_settings.page.backup_now")).hint("server_settings.page.backup_now_hint").show(ui, theme) {
            // The server answers with the list, the new copy on top (relay.rs `BackupRun`).
            state.servers.server_settings_status = if ask_for(state, "backup_run") { StatusLine::done(t("server_settings.page.status_backup")) } else { offline() };
        }
        if widgets::Button::ghost(t("line_admin.refresh")).hint("server_settings.page.backups_refresh_hint").show(ui, theme) && !ask_for(state, "backup_list_request") {
            state.servers.server_settings_status = offline();
        }
    });
    ui.add_space(theme.spacing_md);
    widgets::subsection_label(ui, theme, t("server_settings.page.backups_list"));
    if state.servers.backup_list.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.page.backups_none"));
        return;
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, b) in state.servers.backup_list.iter().enumerate() {
            let old = now.saturating_sub(b.modified_epoch);
            let age = if old < 3600 {
                tf("server_settings.page.age_minutes", &[("n", &(old / 60))])
            } else if old < 86_400 {
                tf("server_settings.page.age_hours", &[("n", &(old / 3600))])
            } else {
                tf("server_settings.page.age_days", &[("n", &(old / 86_400))])
            };
            let size = format!("{:.1} MB", b.size_bytes as f64 / 1_048_576.0); // i18n-exempt: a number and the unit symbol MB
            let ground = if i % 2 == 0 { theme.list_row_bg() } else { theme.list_row_alt_bg() };
            egui::Frame::NONE.fill(ground).inner_margin(theme.spacing_sm).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new(humanity_core::i18n::aside(age, size)).size(theme.font_size_body).color(theme.text_primary()));
                ui.add(egui::Label::new(RichText::new(&b.file).size(theme.font_size_small).color(theme.text_muted())).truncate());
            });
        }
    });
}

/// Format a Unix-ms timestamp as `YYYY-MM-DD HH:MM` (UTC). Used for
/// both the ban and mute panels. Uses the same chrono-free civil-date
/// math as chat.rs::format_full_timestamp (Howard Hinnant's algorithm)
/// so we don't add a dependency.
fn format_ban_date(ms: i64) -> String {
    if ms <= 0 {
        // A dash for "no date": the v0.364 em-dash sweep had turned the old one into ", ".
        return "-".to_string();
    }
    let secs = ms / 1000;
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (hh, mm) = (tod / 3600, (tod % 3600) / 60);
    // Civil date from days since 1970-01-01 (Hinnant).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02} {hh:02}:{mm:02}")
}

// ── The server's settings, a form a topic (settings_draft.rs saves each) ──────

/// The server's name and what it says of itself: what people read before they come in.
fn draw_name(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    settings_draft::edit(ui, theme, state, |ui, theme, draft, _| {
        // Server name + description (v0.478.1 / v0.480) — the server's public
        // identity, shown in the launcher's server browser + chat. Edited HERE
        // (the admin's home for their server).
        widgets::subsection_label(ui, theme, t("server_settings.page.server_name_title"));
        widgets::body_hint(ui, theme, t("server_settings.page.server_name_intro"));
        widgets::form_row(ui, theme, t("server_settings.page.server_name_label"), |ui| {
            // The name and blurb may hold emoji: the pack's pictures (docs/design/emoji.md rung 5).
            widgets::emoji::text_box::show(
                egui::TextEdit::singleline(&mut draft.server_name)
                    .desired_width(280.0)
                    .hint_text(t("server_settings.page.server_name_placeholder"))
                    .layouter(&mut widgets::emoji::text_box::one_line),
                ui,
            ).response.response.hint("server_settings.page.server_name_box_hint");
        });
        ui.add_space(theme.spacing_md);

        widgets::subsection_label(ui, theme, t("server_settings.page.server_description_title"));
        widgets::body_hint(ui, theme, t("server_settings.page.server_description_intro"));
        widgets::emoji::text_box::show(
            egui::TextEdit::multiline(&mut draft.server_description)
                .desired_rows(3)
                .desired_width(360.0)
                .hint_text(t("server_settings.page.server_description_placeholder"))
                .layouter(&mut widgets::emoji::text_box::lines),
            ui,
        ).response.response.hint("server_settings.page.server_description_box_hint");
    });
}

/// How much everybody's files may take together.
fn draw_files_space(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let space = Number { field: "max_total_upload_mb", label: "server_settings.page.disk_cap_label", hint: "server_settings.page.disk_cap_hint", unit: "server_settings.roles.mb", zero: "" };
    settings_draft::edit(ui, theme, state, |ui, theme, draft, _| {
        widgets::body_hint(ui, theme, t("server_settings.page.disk_cap_about"));
        ui.add_space(theme.spacing_xs);
        numbers::row(ui, theme, &space, (1, 1_000_000), &mut draft.max_total_upload_mb);
    });
}

/// How long a room keeps its messages, for every room without a time of its own.
fn draw_keep_rooms(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    settings_draft::edit(ui, theme, state, |ui, theme, draft, cached| {
        widgets::subsection_label(ui, theme, t("keep_time.server_title"));
        widgets::body_hint(ui, theme, t("keep_time.server_intro"));
        widgets::form_row(ui, theme, t("keep_time.label"), |ui| {
            let mut time = Some(draft.message_keep_minutes);
            widgets::keep_time::picker(ui, "server", "keep_time.server_hint", &mut time, None);
            draft.message_keep_minutes = time.unwrap_or(0);
        });
        if widgets::keep_time::shortens(cached.message_keep_minutes, draft.message_keep_minutes) {
            let words = tf("keep_time.shorter_server", &[("time", &widgets::keep_time::words(draft.message_keep_minutes))]);
            ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.warning())).wrap());
        }
    });
}

/// How long a private message waits here for the person it is for.
fn draw_keep_mail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let days = Number { field: "dm_mailbox_ttl_days", label: "server_settings.page.dm_retention_label", hint: "server_settings.page.dm_retention_hint", unit: "numbers.days", zero: "" };
    settings_draft::edit(ui, theme, state, |ui, theme, draft, _| {
        widgets::subsection_label(ui, theme, t("server_settings.page.dm_retention_title"));
        widgets::glossary_note(ui, theme, "server_settings.page.dm_retention_intro");
        ui.add_space(theme.spacing_xs);
        numbers::row(ui, theme, &days, (1, 365), &mut draft.dm_mailbox_ttl_days);
    });
}

/// For experts: the same for messages that came in through an organization, and how many a sender may send (the
/// organisation door, 2026-12-09, relay/handlers/door.rs).
fn draw_keep_org_mail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let days = Number { field: "org_mail_ttl_days", label: "orgs.door.server_ttl", hint: "orgs.door.server_ttl_hint", unit: "numbers.days", zero: "" };
    let budget = Number { field: "door_day_mib", label: "orgs.door.server_budget", hint: "orgs.door.server_budget_hint", unit: "server_settings.roles.mb", zero: "" };
    settings_draft::edit(ui, theme, state, |ui, theme, draft, _| {
        widgets::subsection_label(ui, theme, t("orgs.door.server_title"));
        widgets::body_hint(ui, theme, t("orgs.door.server_intro"));
        ui.add_space(theme.spacing_xs);
        numbers::row(ui, theme, &days, (1, 365), &mut draft.org_mail_ttl_days);
        numbers::row(ui, theme, &budget, crate::relay::storage::DOOR_DAY_MIB_RANGE, &mut draft.door_day_mib);
    });
}

/// For experts: how long the server remembers that an account was erased, and how many of them (BUG-135, the
/// operator's option 2, 2026-10-04: relay/storage/erased_accounts.rs, culled by these two numbers).
fn draw_erased(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let days = Number { field: "erased_accounts_ttl_days", label: "server_settings.page.erased_days_label", hint: "server_settings.page.erased_days_hint", unit: "numbers.days", zero: "" };
    let most = Number { field: "erased_accounts_cap", label: "server_settings.page.erased_cap_label", hint: "server_settings.page.erased_cap_hint", unit: "numbers.accounts", zero: "" };
    settings_draft::edit(ui, theme, state, |ui, theme, draft, _| {
        widgets::subsection_label(ui, theme, t("server_settings.page.erased_title"));
        widgets::glossary_note(ui, theme, "server_settings.page.erased_intro");
        ui.add_space(theme.spacing_xs);
        numbers::row(ui, theme, &days, crate::relay::storage::ERASED_ACCOUNTS_TTL_DAYS_RANGE, &mut draft.erased_accounts_ttl_days);
        numbers::row(ui, theme, &most, crate::relay::storage::ERASED_ACCOUNTS_CAP_RANGE, &mut draft.erased_accounts_cap);
    });
}

/// For experts: the helper programs that can run beside the server: whether each is running, the switch of what it
/// is for, and Start or Stop.
fn draw_services_admin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.services_title"));
    widgets::glossary_note(ui, theme, "server_settings.page.services_intro");
    ui.add_space(theme.spacing_sm);
    let services = state.servers.service_state.clone();
    if services.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.page.services_no_status"));
    }
    let mut pending: Option<(String, &'static str)> = None;
    for svc in &services {
        // Its name in our words; the relay's own label for one we have no words for.
        let release = svc.id == "p2p";
        let name = if release { t("server_settings.page.svc_p2p_name") } else { svc.label.as_str() };
        ui.label(RichText::new(name).size(theme.font_size_body).color(theme.text_primary()).strong());
        let mut says = |words: &str, ink: egui::Color32| {
            ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(ink)).wrap());
        };
        // A program this server does not have (BUG-555): said in words, nothing to start or stop. Since the August
        // 2026 rebuild that is the release seeder on our servers.
        if !svc.daemon_installed {
            says(t("server_settings.page.svc_not_installed"), theme.text_muted());
        } else {
            if svc.daemon_active {
                says(t("server_settings.page.svc_running"), theme.success());
            } else {
                says(t("server_settings.page.svc_stopped"), theme.text_secondary());
            }
            says(t(if svc.daemon_enabled { "server_settings.page.svc_by_itself" } else { "server_settings.page.svc_not_by_itself" }), theme.text_muted());
        }
        ui.add_space(theme.spacing_xs);
        if release && state.servers.server_settings.is_some() {
            settings_draft::edit(ui, theme, state, |ui, theme, draft, _| {
                let (name, on, off) = (t("server_settings.page.svc_p2p_switch"), t("server_settings.page.svc_p2p_on"), t("server_settings.page.svc_p2p_off"));
                widgets::with_hint(ui, "server_settings.page.svc_p2p_hint", |ui| widgets::said_switch(ui, theme, name, &mut draft.p2p_distribution_enabled, on, off));
            });
            ui.add_space(theme.spacing_xs);
            settings_draft::changed_underneath_note(ui, theme, state, settings_draft::SERVICES);
            ui.horizontal_wrapped(|ui| settings_draft::save_buttons(ui, theme, state, settings_draft::SERVICES));
        }
        if svc.daemon_installed {
            ui.push_id(&svc.id, |ui| {
                if svc.daemon_active {
                    if widgets::Button::secondary(t("server_settings.page.svc_stop")).hint("server_settings.page.svc_stop_hint").show(ui, theme) {
                        pending = Some((svc.id.clone(), "stop"));
                    }
                } else if widgets::Button::secondary(t("server_settings.page.svc_start")).hint("server_settings.page.svc_start_hint").show(ui, theme) {
                    pending = Some((svc.id.clone(), "start"));
                }
            });
        }
        ui.add_space(theme.spacing_md);
    }
    if widgets::Button::ghost(t("line_admin.refresh")).hint("server_settings.page.refresh_status_hint").show(ui, theme) {
        pending = Some((String::new(), "refresh"));
    }
    if let Some((svc, action)) = pending {
        send_service_control(state, &svc, action);
    }
}

/// Send a `service_control` WS message (admin-only on the relay). The
/// relay re-checks admin + allowlists service/action; these strings are
/// never used as shell/unit args server-side (see crate::relay::services).
fn send_service_control(state: &GuiState, service: &str, action: &str) {
    if let Some(ref client) = state.chat.ws_client {
        if client.is_connected() {
            let msg = serde_json::json!({
                "type": "service_control",
                "service": service,
                "action": action,
            });
            client.send(&msg.to_string());
        }
    }
}

/// Compact int input with min/max bounds. Used for char-limit + upload-MB rows.
/// The box takes the hint its caller's `with_hint(ui, key, |ui| int_input(..))` leaves waiting
/// (widgets/hint.rs `apply_pending`), so each number says what it is by its own key.
pub(crate) fn int_input(ui: &mut egui::Ui, value: &mut i64, min: i64, max: i64) {
    let mut text = value.to_string();
    let resp = ui.add(
        egui::TextEdit::singleline(&mut text) // hint-exempt: the caller's with_hint reaches it (apply_pending below)
            .desired_width(120.0)
            .char_limit(10),
    );
    let resp = crate::gui::widgets::hint::apply_pending(ui, resp);
    if resp.changed() {
        // Permissive parse — empty / non-numeric leaves the value unchanged
        // so the user can keep typing. Clamp on commit.
        if let Ok(n) = text.parse::<i64>() {
            *value = n.clamp(min, max);
        }
    }
}

// ── Helpers ─────────────────────────────────────────────────────────────────

fn kv_row(ui: &mut egui::Ui, theme: &Theme, key: &str, value: String) {
    // Wrapped: a value too long for the room beside its label (a server's address on a phone)
    // goes onto the next line instead of past the screen's edge (the phone sweep's FIT, 2026-12-15).
    let row = ui.horizontal_wrapped(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(theme.settings_label_width, ui.spacing().interact_size.y),
            Layout::left_to_right(Align::Center),
            |ui| {
                // set_min_width PINS the label column. Without it
                // allocate_ui_with_layout shrinks to the label's text
                // width, so the value crowds the label and adjacent
                // rows don't align (operator bug 2026-05-16). Token,
                // not a magic 160 (settings_label_width = ui-system.md).
                ui.set_min_width(theme.settings_label_width);
                ui.label(
                    RichText::new(key)
                        .size(theme.font_size_small)
                        .color(theme.text_secondary()),
                );
            },
        );
        ui.add_space(theme.spacing_md); // gutter so label/value never collide
        ui.label(
            RichText::new(value)
                .size(theme.font_size_body)
                .color(theme.text_primary())
                .monospace(),
        );
    });
    widgets::finder::note(ui, key, row.response.rect);
    ui.add_space(theme.spacing_xs);
}

/// Like `kv_row`, but the KEY label is a marked string (`[[identity]]`, from `t_marked`): its
/// marked words are underlined and show their glossary card on hover (widgets::glossary_words,
/// the page-wide glossary). Until 2026-12-15 this row had its own Alt+hover card, which looked up
/// "dilithium3", a term `data/glossary.json` does not have, so it never showed.
fn kv_row_marked(ui: &mut egui::Ui, theme: &Theme, marked_key: &str, value: String) {
    ui.horizontal_wrapped(|ui| { // wrapped as kv_row is, for a phone
        ui.allocate_ui_with_layout(
            Vec2::new(theme.settings_label_width, ui.spacing().interact_size.y),
            Layout::left_to_right(Align::Center),
            |ui| {
                // Pin the column (see kv_row) so glossary rows align
                // with plain ones and the value never crowds the label.
                ui.set_min_width(theme.settings_label_width);
                widgets::glossary_words(ui, theme, marked_key, theme.font_size_small, theme.text_secondary());
            },
        );
        ui.add_space(theme.spacing_md); // gutter, matches kv_row
        ui.label(
            RichText::new(value)
                .size(theme.font_size_body)
                .color(theme.text_primary())
                .monospace(),
        );
    });
    ui.add_space(theme.spacing_xs);
}

/// Send a command of the chat's (`/link`, `/redeem`), as if it were typed in the channel that is open there.
pub(crate) fn send_slash(state: &mut GuiState, command: &str) {
    let open = state.chat.chat_active_channel.clone();
    send_slash_in(state, &open, command);
}

/// The same for a command about the channel it is typed in (`/pin`), as if typed in `channel`.
fn send_slash_in(state: &mut GuiState, channel: &str, command: &str) {
    if state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected()) {
        crate::engine::friend_code::note_sent(state, command); // a /redeem's one answer (friend_code.rs)
    }
    if let Some(ref client) = state.chat.ws_client {
        if client.is_connected() {
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
            let msg = serde_json::json!({
                "type": "chat",
                "from": state.profile.profile_public_key,
                "from_name": state.profile.user_name,
                "content": command,
                "timestamp": ts,
                "channel": channel,
            });
            client.send(&msg.to_string());
        }
    }
}

/// Look up the current user's role from the chat user list.
/// Returns one of "owner", "admin", "mod", "member", or "" (unknown).
fn current_user_role(state: &GuiState) -> String {
    state
        .chat.chat_users
        .iter()
        .find(|u| u.public_key == state.profile.profile_public_key)
        .map(|u| u.role.clone())
        .unwrap_or_default()
}

/// The words for a role id (a custom role's id is shown as it is: the server names it). The People
/// page names each person's role with it too.
pub(crate) fn role_label(role: &str) -> String {
    match role {
        "owner" => t("server_settings.page.role_owner").into(),
        "admin" => t("server_settings.page.role_admin").into(),
        "mod" | "moderator" => t("server_settings.page.role_moderator").into(),
        "member" | "user" | "unverified" | "" => t("server_settings.page.role_member").into(),
        other => other.to_string(),
    }
}

/// The server these settings are for: (header label, its address). Always the server the app
/// is on. Until 2026-11-04 a group could be the scope, kept from the relay groups removed on
/// 2026-08-23, whose cog opened this page for a group; nothing opens it for a group now (a group
/// is left or disbanded from its own cog in the chat), and the leftover took the profile card's
/// key for a group's id (BUG-247).
fn resolve_scope(state: &GuiState) -> (String, String) {
    // Name the server LOUDLY (federation-ux.md finding #3): with several
    // servers connected at once, every admin action on this page hits
    // exactly this one -- the title says which, the mono line under it
    // shows the full URL these settings are being sent to.
    let url = resolve_server_url(state);
    let name = crate::gui::pages::chat::server_display_name(&url);
    (tf("server_settings.page.scope", &[("name", &name)]), url)
}

fn resolve_server_url(state: &GuiState) -> String {
    if state.servers.server_url.is_empty() {
        "HumanityOS".to_string() // i18n-exempt: the app's name, the same in every language
    } else {
        state.servers.server_url.clone()
    }
}

fn short_key(key: &str) -> String {
    if key.len() <= 16 {
        key.to_string()
    } else {
        format!("{}…{}", humanity_core::text::prefix(&key, 8), humanity_core::text::suffix(&key, 4))
    }
}

#[cfg(test)]
mod status_tests;

#[cfg(test)]
mod services_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::screen_surface::find_text_in_shapes;

    /// BUG-247: SERVER SETTINGS IS ALWAYS THE SERVER'S, whatever profile card was open last. The
    /// page took a group scope ("Group: <name>", a "Leave group" button that left nothing and only
    /// went back to Chat) whenever the profile card's key matched a group's id, a leftover of the
    /// relay groups removed on 2026-08-23, whose cog opened this page for a group. Nothing opens it
    /// for a group now (a group's own cog in the chat has Leave and Disband), so the scope is gone:
    /// the title names the server, and Disconnect disconnects from it.
    ///
    /// Seen red 2026-11-04 with the scope as it was: "the page never offers to leave a group".
    #[test]
    fn server_settings_is_always_the_servers_whatever_card_was_open() {
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        crate::config::keep_saves_off_disk();
        let mut state = GuiState::default();
        state.servers.server_url = "https://home.example".into();
        state.chat.connected_server_url = state.servers.server_url.clone();
        state.chat.ws_client = Some(crate::net::ws_client::WsClient::recording().0);
        state.chat.p2p_groups = vec![crate::net::api_v2::P2pGroupInfo { group_id: "g1".into(), name: "Garden club".into(), members: vec!["me".into()], is_creator: false }];
        // The one way the old scope could be taken: a card open on a key equal to a group's id.
        state.chat.chat_user_modal_key = "g1".into();
        let frame = |state: &mut GuiState, events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 2000.0))), events, ..Default::default() };
            ctx.run_pass(input, |ctx| draw(ctx, &theme, state))
        };
        for _ in 0..3 {
            frame(&mut state, Vec::new());
        }
        let out = frame(&mut state, Vec::new());
        assert!(find_text_in_shapes(&out.shapes, "Leave group").is_none(), "the page never offers to leave a group");
        assert!(find_text_in_shapes(&out.shapes, "Group: Garden club").is_none(), "nor names one as its scope");
        let disconnect = find_text_in_shapes(&out.shapes, t("chat.disconnect_server")).expect("Disconnect from server is drawn").rect.center();
        let m = egui::Modifiers::default();
        frame(&mut state, vec![egui::Event::PointerMoved(disconnect)]);
        frame(&mut state, vec![egui::Event::PointerButton { pos: disconnect, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        frame(&mut state, vec![egui::Event::PointerButton { pos: disconnect, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
        assert!(state.chat.ws_client.is_none(), "and Disconnect disconnects from the server");
    }
}
