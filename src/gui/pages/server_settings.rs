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
//! chat's commands (`/kick`, `/ban`, `/lockdown`), which the relay checks and does.

use egui::{Align, Color32, Layout, RichText, Vec2};

use crate::gui::pages::{fleet_ledger, game_admin, gameplay_rules_admin, world_clock_admin};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::{with_hint, Hint as _};
use crate::gui::{GuiPage, GuiState};
use crate::gui::areas::servers::StatusLine;
// Every word on this page comes from data/i18n/en.json by key (server_settings.page.*).
use humanity_core::i18n::{fill, t, t_marked, tf, tn};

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

/// An admin erases another person's data (10i, 2026-10-10): the Members topic's "Erase their data",
/// its confirm and the server's receipt.
pub(crate) mod admin_erase;
use crate::engine::member_rows;

/// Each role's upload limits, under the roles table (the Media follow-ups B1 to B5, 2026-10-11).
pub(crate) mod role_limits;

/// The admin console on the server's action registry (2026-10-22, docs/design/in-app-ops.md):
/// the requests and answers, Alert channels, Federation, and Every admin action with the log.
pub(crate) mod admin_api;
pub(crate) mod alerts;
// Flood defense (2026-11-27, docs/design/flood-defense.md): the registry's `flood.*` actions.
pub(crate) mod flood;
// What an owner sets of the shared world (docs/design/flood-defense.md sections 15 and 17, and the homes on the ship):
// the registry's `line.*`, `traffic.*` and `homes.*` actions.
pub(crate) mod homes;
pub(crate) mod traffic;
pub(crate) mod world_line;
pub(crate) mod federation;
pub(crate) mod all_actions;
/// Continuous backup, under Backups (2026-10-22): status, the restore drill, where the copies go,
/// and whose backups this server keeps.
pub(crate) mod continuous_backup;

/// The height of a row in the page's tables: every cell of a row has it, whatever it holds.
const ROW_H: f32 = 26.0;

/// Draws one part of a topic.
type Draw = fn(&mut egui::Ui, &Theme, &mut GuiState);

/// Every part, by its id in data/gui/server_settings.json (which says where it stands and who sees it), and
/// the server's settings it edits, saved by its topic's one Save.
const PARTS: &[(&str, Draw, &settings_draft::Fields)] = &[
    ("overview", overview::draw, &[]),
    ("here", draw_here, &[]),
    ("codes", draw_codes, &[]),
    ("operator", |ui, theme, state| operator::draw(ui, theme, state, &current_user_role(state)), &[]),
    ("ownership", owner::draw_owner, &[]),
    ("pin", draw_pin, &[]),
    ("channels", channels::draw, &[]),
    ("reports", |ui, theme, state| reports::draw(ui, theme, state, crate::net::roles::is_admin_role(&current_user_role(state))), &[]),
    ("reports_clear", draw_reports_clear, &[]),
    ("held", held::draw, &[]),
    ("keep_rooms", draw_keep_rooms, settings_draft::KEEP_ROOMS),
    ("keep_mail", draw_keep_mail, settings_draft::KEEP_MAIL),
    ("keep_org_mail", draw_keep_org_mail, settings_draft::KEEP_ORG_MAIL),
    ("somebody", draw_somebody, &[]),
    ("manage", draw_manage, &[]),
    ("members", draw_members, &[]),
    ("roles", draw_roles_admin, &[]),
    ("joining", draw_joining, &[]),
    ("muted", draw_muted_admin, &[]),
    ("banned", draw_banned_admin, &[]),
    ("homes", homes::draw, &[]),
    ("home_release", game_admin::draw_plot_release, &[]),
    ("line", world_line::draw, &[]),
    ("game_rules", gameplay_rules_admin::draw, &[]),
    ("game_clock", world_clock_admin::draw, &[]),
    ("game_supply", fleet_ledger::draw_admin, &[]),
    ("game_bans", game_admin::draw_bans, &[]),
    ("name", draw_name, settings_draft::NAME),
    ("files", draw_files_limits, settings_draft::FILES),
    ("files_page", draw_files_pointer, &[]),
    ("flood", flood::draw, &[]),
    ("erased", draw_erased, settings_draft::ERASED),
    ("linked", federation::draw, &[]),
    ("health", draw_system_health_admin, &[]),
    ("services", draw_services_admin, &[]),
    ("warnings", alerts::draw, &[]),
    ("backups", draw_backups_admin, &[]),
    ("continuous", continuous_backup::draw, &[]),
    ("traffic", traffic::draw, &[]),
    ("books", |ui, theme, state| books::draw(ui, theme, state, &current_user_role(state)), &[]),
    ("cleanup", draw_cleanup, &[]),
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

/// Those, and the settings of the two tables that have a Save of their own in a row: what the dot in the list
/// of topics tells about.
fn fields_of(id: &str) -> &'static settings_draft::Fields {
    match id {
        "roles" => settings_draft::MASTER,
        "services" => settings_draft::SERVICES,
        _ => form_fields(id),
    }
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // The registry's answers, whatever topic asked for them and whichever is shown now.
    admin_api::drain(state, ctx);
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

/// You on this server: its address, your key, your role; the ways to your profile and your notices; and Disconnect.
fn draw_here(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // The underlined words are the glossary's (widgets::glossary_words): resting the pointer on
    // one shows its card. The old Alt+hover tip described a mechanism this page no longer uses.
    widgets::body_hint(ui, theme, t("server_settings.page.glossary_tip"));
    ui.add_space(theme.spacing_sm);

    kv_row(ui, theme, t("server_settings.page.connected_server"), resolve_server_url(state));
    // Identity is your Dilithium3 (ML-DSA-65) public key -- the post-quantum
    // chat identity since the full-PQ cutover (v0.262+). The old "ed25519"
    // label here was crypto doc-drift: the VALUE shown has been the Dilithium
    // hex since Inc3 (fixed 2026-07-04, snapshot sweep tail). Its label marks
    // [[identity]] for the glossary card (the old Alt+hover looked up "dilithium3",
    // a term the glossary does not have, so it never showed).
    kv_row_marked(ui, theme, t_marked("server_settings.page.your_identity"), short_key(&state.profile.profile_public_key));
    kv_row(ui, theme, t("server_settings.page.network_status"), state.chat.ws_status.clone());
    let role = current_user_role(state);
    kv_row(ui, theme, t("server_settings.page.your_role"), role_label(&role));

    ui.add_space(theme.spacing_md);
    ui.horizontal(|ui| {
        if widgets::Button::secondary(t("server_settings.page.open_profile"))
            .hint("server_settings.page.open_profile_hint")
            .show(ui, theme)
        {
            // The Profile page IS the profile editor, so land there directly on the
            // Identity section. How::From, so Escape returns to ServerSettings.
            state.profile.active_profile_section = "identity".to_string();
            state.go(GuiPage::Profile, crate::gui::How::From);
        }
        ui.add_space(theme.spacing_sm);
        if widgets::Button::secondary(t("server_settings.page.notification_prefs"))
            .hint("server_settings.page.notification_prefs_hint")
            .show(ui, theme)
        {
            state.go(GuiPage::Settings, crate::gui::How::From);
        }
    });

    ui.add_space(theme.spacing_md);
    ui.separator();
    ui.add_space(theme.spacing_sm);

    // Disconnect (was the old "danger zone" action — leaves it in user scope
    // because anyone can disconnect themselves). This page is always the server's: a group
    // is left from its own cog in the chat (BUG-247).
    if widgets::Button::danger(t("chat.disconnect_server")).hint("chat.disconnect_server_hint").show(ui, theme) {
        // The one Disconnect path (gui/connections.rs), shared with the Chat page.
        state.disconnect_active();
        state.go(GuiPage::Chat, crate::gui::How::Beside);
    }
}

/// The invite link, and the codes for a friend and for another device of yours.
fn draw_codes(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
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

    ui.add_space(theme.spacing_md);
    ui.separator();
    ui.add_space(theme.spacing_sm);

    // ── Device & friend codes (v0.722 commands-to-buttons pass) ──
    // /link, /revoke, /friend-code and /redeem only existed as typed
    // commands. The relay replies privately in the active chat channel.
    widgets::subsection_label(ui, theme, t("server_settings.page.codes_title"));
    widgets::body_hint(ui, theme, t("server_settings.page.codes_intro"));
    ui.add_space(theme.spacing_xs);
    ui.horizontal(|ui| {
        if widgets::Button::secondary(t("server_settings.page.link_code"))
            .hint("server_settings.page.link_code_hint")
            .show(ui, theme)
        {
            send_slash(state, "/link");
            state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_link_sent"));
        }
        ui.add_space(theme.spacing_sm);
        if widgets::Button::secondary(t("server_settings.page.friend_code"))
            .hint("server_settings.page.friend_code_hint")
            .show(ui, theme)
        {
            // The protected setup locks making a code as it locks redeeming one: the code lets
            // someone else start a friendship without asking (engine/friend_code.rs).
            if crate::engine::friend_code::request_code(state) {
                state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_friend_code_sent"));
            }
        }
    });
    ui.add_space(theme.spacing_xs);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(t("server_settings.page.redeem_label"))
                .size(theme.font_size_small)
                .color(theme.text_secondary()),
        );
        ui.add(
            egui::TextEdit::singleline(&mut state.servers.redeem_code_draft)
                .desired_width(120.0)
                .hint_text(t("server_settings.page.redeem_placeholder")),
        ).hint("server_settings.page.redeem_box_hint");
        let code_ok = !state.servers.redeem_code_draft.trim().is_empty();
        ui.add_enabled_ui(code_ok, |ui| {
            if widgets::Button::secondary(t("server_settings.page.redeem"))
                .hint("server_settings.page.redeem_hint")
                .show(ui, theme)
            {
                let code = state.servers.redeem_code_draft.trim().to_string();
                let cmd = format!("/redeem {}", code);
                // Step G: redeeming makes a friend, so the protected setup asks its PIN
                // first; a right PIN sends it (engine/protected.rs `perform`).
                if crate::engine::protected::allows(state, crate::net::protected::ProtectedAction::RedeemFriendCode(code)) {
                    send_slash(state, &cmd);
                    state.servers.server_settings_status = StatusLine::done(tf("server_settings.page.status_sent_result", &[("command", &cmd)]));
                }
                state.servers.redeem_code_draft.clear();
            }
        });
    });
    ui.add_space(theme.spacing_xs);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(t("server_settings.page.revoke_label"))
                .size(theme.font_size_small)
                .color(theme.text_secondary()),
        );
        ui.add(
            egui::TextEdit::singleline(&mut state.servers.revoke_key_draft)
                .desired_width(160.0)
                .hint_text(t("server_settings.page.revoke_placeholder")),
        ).hint("server_settings.page.revoke_box_hint");
        let key_ok = state.servers.revoke_key_draft.trim().len() >= 4;
        ui.add_enabled_ui(key_ok, |ui| {
            if widgets::Button::danger(t("server_settings.page.revoke"))
                .hint("server_settings.page.revoke_hint")
                .show(ui, theme)
            {
                let cmd = format!("/revoke {}", state.servers.revoke_key_draft.trim());
                send_slash(state, &cmd);
                state.servers.server_settings_status = StatusLine::done(tf("server_settings.page.status_sent_result", &[("command", &cmd)]));
                state.servers.revoke_key_draft.clear();
            }
        });
    });
}

// ── For moderators ──────────────────────────────────────────────────────────

/// One person by name: mute, unmute or kick them.
fn draw_somebody(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::glossary_note(ui, theme, "server_settings.page.mod_intro");
    ui.add_space(theme.spacing_sm);

    widgets::form_row(ui, theme, t("server_settings.page.target_user"), |ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.servers.server_settings_target_user)
                .desired_width(220.0)
                .hint_text(t("server_settings.page.target_placeholder")),
        ).hint("server_settings.page.target_box_hint");
    });

    ui.add_space(theme.spacing_sm);

    let target_valid = !state.servers.server_settings_target_user.trim().is_empty();
    ui.add_enabled_ui(target_valid, |ui| {
        ui.horizontal(|ui| {
            if widgets::Button::secondary(t("server_settings.page.mute"))
                .hint("server_settings.page.mute_hint")
                .show(ui, theme)
            {
                let cmd = format!("/mute {}", state.servers.server_settings_target_user.trim());
                send_slash(state, &cmd);
                state.servers.server_settings_status = StatusLine::done(sent_line(&cmd));
            }
            ui.add_space(theme.spacing_sm);
            if widgets::Button::secondary(t("server_settings.page.unmute"))
                .hint("server_settings.page.unmute_hint")
                .show(ui, theme)
            {
                let cmd = format!("/unmute {}", state.servers.server_settings_target_user.trim());
                send_slash(state, &cmd);
                state.servers.server_settings_status = StatusLine::done(sent_line(&cmd));
            }
            ui.add_space(theme.spacing_sm);
            if widgets::Button::danger(t("server_settings.page.kick"))
                .hint("server_settings.page.kick_hint")
                .show(ui, theme)
            {
                let cmd = format!("/kick {}", state.servers.server_settings_target_user.trim());
                send_slash(state, &cmd);
                state.servers.server_settings_status = StatusLine::done(sent_line(&cmd));
            }
        });
    });
}

/// Pin the newest message of the channel open in Chat.
fn draw_pin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.channel_mod_title"));
    widgets::body_hint(ui, theme, t("server_settings.page.channel_mod_intro"));
    ui.add_space(theme.spacing_xs);
    ui.horizontal(|ui| {
        if widgets::Button::secondary(t("server_settings.page.pin_last"))
            .hint("server_settings.page.pin_last_hint")
            .show(ui, theme)
        {
            send_slash(state, "/pin");
            state.servers.server_settings_status = StatusLine::done(sent_line("/pin"));
        }
    });
}

/// Clear every report. For admins: the relay refuses anybody else.
fn draw_reports_clear(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.horizontal(|ui| {
        // /reports-clear had no button anywhere (v0.722 commands-to-buttons
        // pass). Admin-only server-side; the relay rejects others politely.
        if state.servers.server_settings_confirm_action.as_deref() == Some("/reports-clear") {
            if widgets::Button::danger(t("server_settings.page.reports_clear_confirm"))
                .hint("server_settings.page.reports_clear_confirm_hint")
                .show(ui, theme)
            {
                send_slash(state, "/reports-clear");
                state.servers.server_settings_status = StatusLine::done(sent_line("/reports-clear"));
                state.servers.server_settings_confirm_action = None;
            }
            if widgets::Button::secondary(t("common.cancel")).hint("server_settings.page.reports_clear_cancel_hint").show(ui, theme) {
                state.servers.server_settings_confirm_action = None;
            }
        } else if widgets::Button::secondary(t("server_settings.page.reports_clear"))
            .hint("server_settings.page.reports_clear_hint")
            .show(ui, theme)
        {
            state.servers.server_settings_confirm_action = Some("/reports-clear".to_string());
        }
    });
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

/// Who may join: lockdown, and a code that lets one person in.
fn draw_joining(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.registration_title"));
    widgets::glossary_note(ui, theme, "server_settings.page.registration_intro");
    ui.add_space(theme.spacing_xs);
    ui.horizontal(|ui| {
        if widgets::Button::secondary(t("server_settings.page.toggle_lockdown"))
            .hint("server_settings.page.toggle_lockdown_hint")
            .show(ui, theme)
        {
            send_slash(state, "/lockdown");
            state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_lockdown"));
        }
        ui.add_space(theme.spacing_sm);
        if widgets::Button::primary(t("server_settings.page.invite_code"))
            .hint("server_settings.page.invite_code_hint")
            .show(ui, theme)
        {
            send_slash(state, "/invite");
            state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_invite"));
        }
    });
}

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

/// What an admin does with one person: verify, promote, mark as a donor, ban, free their name.
fn draw_manage(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.user_mgmt_title"));
    widgets::body_hint(
        ui, theme,
        &tf(
            "server_settings.page.user_mgmt_intro",
            &[("name", &if state.servers.server_settings_target_user.trim().is_empty() {
                t("server_settings.page.user_mgmt_empty").to_string()
            } else {
                state.servers.server_settings_target_user.trim().to_string()
            })],
        ),
    );
    ui.add_space(theme.spacing_xs);
    let user_valid = !state.servers.server_settings_target_user.trim().is_empty();
    ui.add_enabled_ui(user_valid, |ui| {
        ui.horizontal(|ui| {
            if widgets::Button::secondary(t("server_settings.page.verify"))
                .hint("server_settings.page.verify_hint")
                .show(ui, theme)
            {
                let cmd = format!("/verify {}", state.servers.server_settings_target_user.trim());
                send_slash(state, &cmd);
                state.servers.server_settings_status = StatusLine::done(sent_line(&cmd));
            }
            ui.add_space(theme.spacing_sm);
            if widgets::Button::secondary(t("server_settings.page.promote_mod"))
                .hint("server_settings.page.promote_mod_hint")
                .show(ui, theme)
            {
                let cmd = format!("/mod {}", state.servers.server_settings_target_user.trim());
                send_slash(state, &cmd);
                state.servers.server_settings_status = StatusLine::done(sent_line(&cmd));
            }
            ui.add_space(theme.spacing_sm);
            if widgets::Button::danger(t("server_settings.page.ban"))
                .hint("server_settings.page.ban_hint")
                .show(ui, theme)
            {
                let cmd = format!("/ban {}", state.servers.server_settings_target_user.trim());
                send_slash(state, &cmd);
                state.servers.server_settings_status = StatusLine::done(sent_line(&cmd));
            }
        });
        // Second row (v0.722 commands-to-buttons pass): the reversals +
        // donor mark had slash commands but no buttons.
        ui.add_space(theme.spacing_xs);
        ui.horizontal(|ui| {
            if widgets::Button::secondary(t("server_settings.page.remove_verified"))
                .hint("server_settings.page.remove_verified_hint")
                .show(ui, theme)
            {
                let cmd = format!("/unverify {}", state.servers.server_settings_target_user.trim());
                send_slash(state, &cmd);
                state.servers.server_settings_status = StatusLine::done(sent_line(&cmd));
            }
            ui.add_space(theme.spacing_sm);
            if widgets::Button::secondary(t("server_settings.page.remove_mod"))
                .hint("server_settings.page.remove_mod_hint")
                .show(ui, theme)
            {
                let cmd = format!("/unmod {}", state.servers.server_settings_target_user.trim());
                send_slash(state, &cmd);
                state.servers.server_settings_status = StatusLine::done(sent_line(&cmd));
            }
            ui.add_space(theme.spacing_sm);
            if widgets::Button::secondary(t("server_settings.page.mark_donor"))
                .hint("server_settings.page.mark_donor_hint")
                .show(ui, theme)
            {
                let cmd = format!("/donor {}", state.servers.server_settings_target_user.trim());
                send_slash(state, &cmd);
                state.servers.server_settings_status = StatusLine::done(sent_line(&cmd));
            }
            ui.add_space(theme.spacing_sm);
            // /name-release deletes EVERY key association for the name —
            // account recovery / squatter cleanup. Destructive, so confirm.
            if state.servers.server_settings_confirm_action.as_deref() == Some("/name-release") {
                if widgets::Button::danger(t("server_settings.page.release_confirm"))
                    .hint("server_settings.page.release_confirm_hint")
                    .show(ui, theme)
                {
                    let cmd = format!("/name-release {}", state.servers.server_settings_target_user.trim());
                    send_slash(state, &cmd);
                    state.servers.server_settings_status = StatusLine::done(sent_line(&cmd));
                    state.servers.server_settings_confirm_action = None;
                }
                if widgets::Button::secondary(t("common.cancel")).hint("server_settings.page.release_cancel_hint").show(ui, theme) {
                    state.servers.server_settings_confirm_action = None;
                }
            } else if widgets::Button::danger(t("server_settings.page.release_name"))
                .hint("server_settings.page.release_name_hint")
                .show(ui, theme)
            {
                state.servers.server_settings_confirm_action = Some("/name-release".to_string());
            }
        });
    });
}

/// Empty a channel or all of them, and free the names nobody uses.
fn draw_cleanup(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // ── Server maintenance (v0.722 commands-to-buttons pass): /wipe,
    // /wipe-all and /gc had no clickable path. All three echo their
    // result privately in chat; the destructive two confirm first.
    widgets::subsection_label(ui, theme, t("server_settings.page.maint_title"));
    widgets::body_hint(
        ui, theme,
        &tf(
            "server_settings.page.maint_intro",
            &[("channel", &if state.chat.chat_active_channel.is_empty() { humanity_protocol::chat_access::MAIN_CHANNEL } else { state.chat.chat_active_channel.as_str() })],
        ),
    );
    ui.add_space(theme.spacing_xs);
    ui.horizontal(|ui| {
        if state.servers.server_settings_confirm_action.as_deref() == Some("/wipe") {
            if widgets::Button::danger(t("server_settings.page.wipe_confirm"))
                .hint("server_settings.page.wipe_confirm_hint")
                .show(ui, theme)
            {
                send_slash(state, "/wipe");
                state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_wipe"));
                state.servers.server_settings_confirm_action = None;
            }
            if widgets::Button::secondary(t("common.cancel")).hint("server_settings.page.wipe_cancel_hint").show(ui, theme) {
                state.servers.server_settings_confirm_action = None;
            }
        } else if widgets::Button::danger(t("server_settings.page.wipe"))
            .hint("server_settings.page.wipe_hint")
            .show(ui, theme)
        {
            state.servers.server_settings_confirm_action = Some("/wipe".to_string());
        }
        ui.add_space(theme.spacing_sm);
        if state.servers.server_settings_confirm_action.as_deref() == Some("/wipe-all") {
            if widgets::Button::danger(t("server_settings.page.wipe_all_confirm"))
                .hint("server_settings.page.wipe_all_confirm_hint")
                .show(ui, theme)
            {
                send_slash(state, "/wipe-all");
                state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_wipe_all"));
                state.servers.server_settings_confirm_action = None;
            }
            if widgets::Button::secondary(t("common.cancel")).hint("server_settings.page.wipe_all_cancel_hint").show(ui, theme) {
                state.servers.server_settings_confirm_action = None;
            }
        } else if widgets::Button::danger(t("server_settings.page.wipe_all"))
            .hint("server_settings.page.wipe_all_hint")
            .show(ui, theme)
        {
            state.servers.server_settings_confirm_action = Some("/wipe-all".to_string());
        }
        ui.add_space(theme.spacing_sm);
        if widgets::Button::secondary(t("server_settings.page.clean_names"))
            .hint("server_settings.page.clean_names_hint")
            .show(ui, theme)
        {
            send_slash(state, "/gc");
            state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_clean_names"));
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

/// Banned-users admin panel. Lists every key in the relay's
/// `banned_keys` table (name captured at ban time) with a per-row
/// Unban button. The list is admin-only — the relay targets the
/// `banned_list` message at the requesting admin so it never leaks.
///
/// The panel auto-requests the list once per session the first time an
/// admin opens this section; a manual Refresh re-fetches it.
fn draw_banned_admin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.banned_title"));
    widgets::glossary_note(ui, theme, "server_settings.page.banned_intro");
    ui.add_space(theme.spacing_xs);

    // Auto-request once per session so the panel isn't empty on first
    // open. `chat_banned_requested` is reset on disconnect (lib.rs).
    if !state.chat.chat_banned_requested {
        send_banned_list_request(state);
        state.chat.chat_banned_requested = true;
    }

    ui.horizontal(|ui| {
        if widgets::Button::secondary(t("common.refresh"))
            .hint("server_settings.page.banned_refresh_hint")
            .show(ui, theme)
        {
            send_banned_list_request(state);
            state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_ban_list"));
        }
        ui.add_space(theme.spacing_sm);
        ui.colored_label(
            theme.text_muted(),
            tf("server_settings.page.banned_count", &[("n", &state.chat.chat_banned_users.len())]),
        );
    });
    ui.add_space(theme.spacing_sm);

    if state.chat.chat_banned_users.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.page.banned_none"));
        return;
    }

    // Collect the unban target outside the loop (can't mutate `state`
    // while iterating a clone of its field — same pattern as roles).
    let banned = state.chat.chat_banned_users.clone();
    let mut unban_key: Option<String> = None;
    for b in &banned {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            // Name (or a placeholder for pre-v0.245 bans with no name).
            let shown_name = if b.name.trim().is_empty() {
                t("server_settings.page.banned_unknown_name").to_string()
            } else {
                b.name.clone()
            };
            ui.add_sized(
                [180.0, 22.0],
                crate::gui::widgets::emoji::Label::new(
                    egui::RichText::new(shown_name)
                        .color(theme.text_primary())
                        .size(theme.body_size),
                )
                .truncate(),
            );
            // Short key.
            let short_key = if b.public_key.len() > 16 {
                format!("{}…", humanity_core::text::prefix(&b.public_key, 16))
            } else {
                b.public_key.clone()
            };
            ui.add_sized(
                [150.0, 22.0],
                egui::Label::new(
                    egui::RichText::new(short_key)
                        .color(theme.text_muted())
                        .size(theme.body_size * 0.9)
                        .monospace(),
                ),
            );
            // Banned-at date.
            ui.add_sized(
                [160.0, 22.0],
                egui::Label::new(
                    egui::RichText::new(format_ban_date(b.banned_at))
                        .color(theme.text_muted())
                        .size(theme.body_size * 0.9),
                ),
            );
            if widgets::Button::secondary(t("server_settings.page.unban"))
                .hint("server_settings.page.unban_hint")
                .show(ui, theme)
            {
                unban_key = Some(b.public_key.clone());
            }
        });
        ui.add_space(2.0);
    }

    if let Some(key) = unban_key {
        send_unban(state, &key);
        state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_unban"));
    }
}

/// Backups panel (v0.938, in-app-ops gap #2): list backups/ + "Back up now".
/// The button takes a live VACUUM INTO snapshot server-side - works on any
/// host, no shell scripts. Restore stays an attended host-side procedure
/// (documented in SELF-HOSTING); this panel is status + take-one.
fn draw_backups_admin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.backups_title"));
    // The keep count comes from the relay's own constant, so this text and
    // the pruning can never disagree. The relay half is compiled into the
    // native build too (the list type above already comes from it).
    let kept = crate::relay::storage::backups::MANUAL_BACKUPS_KEPT;
    // Marked words (snapshot, self-hosting) with the count filled in: `fill` keeps the marks.
    let intro = fill(t_marked("server_settings.page.backups_intro"), &[("kept", &kept)]);
    widgets::glossary_words(ui, theme, &intro, theme.font_size_small, theme.text_muted());
    ui.add_space(theme.spacing_xs);

    if !state.servers.backup_list_requested {
        send_backup_list_request(state);
        state.servers.backup_list_requested = true;
    }

    ui.horizontal(|ui| {
        // The hint says "the number is above" rather than repeating it: a hint is a key's words.
        if widgets::Button::primary(t("server_settings.page.backup_now"))
            .hint("server_settings.page.backup_now_hint")
            .show(ui, theme)
        {
            if let Some(ref client) = state.chat.ws_client {
                if client.is_connected() {
                    client.send(&serde_json::json!({ "type": "backup_run" }).to_string());
                    state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_backup"));
                }
            }
        }
        ui.add_space(theme.spacing_sm);
        if widgets::Button::secondary(t("common.refresh"))
            .hint("server_settings.page.backups_refresh_hint")
            .show(ui, theme)
        {
            send_backup_list_request(state);
            state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_backup_list"));
        }
        ui.add_space(theme.spacing_sm);
        let n = state.servers.backup_list.len();
        ui.colored_label(
            theme.text_muted(),
            tn("server_settings.page.backups_count", n as i64, &[("n", &n)]),
        );
    });
    ui.add_space(theme.spacing_sm);

    if state.servers.backup_list.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.page.backups_none"));
        return;
    }

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    for b in &state.servers.backup_list {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add_sized(
                [240.0, 22.0],
                egui::Label::new(
                    egui::RichText::new(&b.file)
                        .size(theme.font_size_small)
                        .color(theme.text_primary()),
                ),
            );
            ui.colored_label(
                theme.text_muted(),
                format!("{:.1} MB", b.size_bytes as f64 / 1_048_576.0), // i18n-exempt: a number and the unit symbol MB
            );
            let age_secs = now.saturating_sub(b.modified_epoch);
            let age = if age_secs < 3600 {
                tf("server_settings.page.age_minutes", &[("n", &(age_secs / 60))])
            } else if age_secs < 86_400 {
                tf("server_settings.page.age_hours", &[("n", &(age_secs / 3600))])
            } else {
                tf("server_settings.page.age_days", &[("n", &(age_secs / 86_400))])
            };
            ui.colored_label(theme.text_muted(), age);
        });
    }
}

/// Send a `backup_list_request` (admin-gated; relay replies privately).
fn send_backup_list_request(state: &GuiState) {
    if let Some(ref client) = state.chat.ws_client {
        if client.is_connected() {
            let msg = serde_json::json!({ "type": "backup_list_request" });
            client.send(&msg.to_string());
        }
    }
}

/// Send a `banned_list_request` (admin-gated; relay replies privately).
fn send_banned_list_request(state: &GuiState) {
    if let Some(ref client) = state.chat.ws_client {
        if client.is_connected() {
            let msg = serde_json::json!({ "type": "banned_list_request" });
            client.send(&msg.to_string());
        }
    }
}

/// Send an `unban` for the given public key (admin-gated server-side).
fn send_unban(state: &GuiState, public_key: &str) {
    if let Some(ref client) = state.chat.ws_client {
        if client.is_connected() {
            let msg = serde_json::json!({ "type": "unban", "target": public_key });
            client.send(&msg.to_string());
        }
    }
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

/// Muted-users mod panel. Lists every key in `muted_members` (name
/// captured at mute time) with a per-row Unmute. Mirrors the
/// Banned-users panel but lives in the MOD section because mute is a
/// mod-level action. The list is mod-only — the relay targets the
/// `muted_list` message at the requesting mod so it never leaks.
fn draw_muted_admin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.muted_title"));
    widgets::glossary_note(ui, theme, "server_settings.page.muted_intro");
    ui.add_space(theme.spacing_xs);

    if !state.chat.chat_muted_requested {
        send_muted_list_request(state);
        state.chat.chat_muted_requested = true;
    }

    ui.horizontal(|ui| {
        if widgets::Button::secondary(t("common.refresh"))
            .hint("server_settings.page.muted_refresh_hint")
            .show(ui, theme)
        {
            send_muted_list_request(state);
            state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_mute_list"));
        }
        ui.add_space(theme.spacing_sm);
        ui.colored_label(
            theme.text_muted(),
            tf("server_settings.page.muted_count", &[("n", &state.chat.chat_muted_users.len())]),
        );
    });
    ui.add_space(theme.spacing_sm);

    if state.chat.chat_muted_users.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.page.muted_none"));
        return;
    }

    let muted = state.chat.chat_muted_users.clone();
    let mut unmute_key: Option<String> = None;
    for m in &muted {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let shown_name = if m.name.trim().is_empty() {
                t("server_settings.page.muted_unknown_name").to_string()
            } else {
                m.name.clone()
            };
            ui.add_sized(
                [180.0, 22.0],
                crate::gui::widgets::emoji::Label::new(
                    egui::RichText::new(shown_name)
                        .color(theme.text_primary())
                        .size(theme.body_size),
                )
                .truncate(),
            );
            let short_key = if m.public_key.len() > 16 {
                format!("{}…", humanity_core::text::prefix(&m.public_key, 16))
            } else {
                m.public_key.clone()
            };
            ui.add_sized(
                [150.0, 22.0],
                egui::Label::new(
                    egui::RichText::new(short_key)
                        .color(theme.text_muted())
                        .size(theme.body_size * 0.9)
                        .monospace(),
                ),
            );
            ui.add_sized(
                [160.0, 22.0],
                egui::Label::new(
                    egui::RichText::new(format_ban_date(m.muted_at))
                        .color(theme.text_muted())
                        .size(theme.body_size * 0.9),
                ),
            );
            if widgets::Button::secondary(t("server_settings.page.unmute"))
                .hint("server_settings.page.unmute_row_hint")
                .show(ui, theme)
            {
                unmute_key = Some(m.public_key.clone());
            }
        });
        ui.add_space(2.0);
    }

    if let Some(key) = unmute_key {
        send_unmute(state, &key);
        state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_unmute"));
    }
}

/// Send a `muted_list_request` (mod-gated; relay replies privately).
fn send_muted_list_request(state: &GuiState) {
    if let Some(ref client) = state.chat.ws_client {
        if client.is_connected() {
            let msg = serde_json::json!({ "type": "muted_list_request" });
            client.send(&msg.to_string());
        }
    }
}

/// Send an `unmute` for the given public key (mod-gated server-side).
fn send_unmute(state: &GuiState, public_key: &str) {
    if let Some(ref client) = state.chat.ws_client {
        if client.is_connected() {
            let msg = serde_json::json!({ "type": "unmute", "target": public_key });
            client.send(&msg.to_string());
        }
    }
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

/// How much everybody's files may take together, and which kinds are allowed.
fn draw_files_limits(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    settings_draft::edit(ui, theme, state, |ui, theme, draft, _| {
        // Each number box takes its hint from `with_hint` (int_input applies the waiting hint).
        widgets::form_row(ui, theme, t("server_settings.page.disk_cap_label"), |ui| {
            with_hint(ui, "server_settings.page.disk_cap_hint", |ui| int_input(ui, &mut draft.max_total_upload_mb, 1, 1_000_000));
        });
        widgets::form_row(ui, theme, t("server_settings.page.extensions_label"), |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut draft.allowed_file_extensions)
                    .desired_width(280.0)
                    .hint_text("png,jpg,pdf,…"), // i18n-exempt: file extensions, the same in every language
            ).hint("server_settings.page.extensions_hint");
        });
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
    settings_draft::edit(ui, theme, state, |ui, theme, draft, _| {
        widgets::subsection_label(ui, theme, t("server_settings.page.dm_retention_title"));
        widgets::glossary_note(ui, theme, "server_settings.page.dm_retention_intro");
        widgets::form_row(ui, theme, t("server_settings.page.dm_retention_label"), |ui| {
            with_hint(ui, "server_settings.page.dm_retention_hint", |ui| int_input(ui, &mut draft.dm_mailbox_ttl_days, 1, 365));
        });
    });
}

/// The same for messages that came in through an organization, and how many a sender may send.
fn draw_keep_org_mail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    settings_draft::edit(ui, theme, state, |ui, theme, draft, _| {
        // The organisation door (rung 0, 2026-12-09, relay/handlers/door.rs): how long notes that
        // came in through an organisation pass wait, and each sender's daily allowance of them.
        widgets::subsection_label(ui, theme, t("orgs.door.server_title"));
        widgets::body_hint(ui, theme, t("orgs.door.server_intro"));
        widgets::form_row(ui, theme, t("orgs.door.server_ttl"), |ui| {
            with_hint(ui, "server_settings.page.org_ttl_box_hint", |ui| int_input(ui, &mut draft.org_mail_ttl_days, 1, 365));
        });
        widgets::body_hint(ui, theme, t("orgs.door.server_ttl_hint"));
        let (lo, hi) = crate::relay::storage::DOOR_DAY_MIB_RANGE;
        widgets::form_row(ui, theme, t("orgs.door.server_budget"), |ui| {
            with_hint(ui, "server_settings.page.door_budget_box_hint", |ui| int_input(ui, &mut draft.door_day_mib, lo, hi));
        });
        widgets::body_hint(ui, theme, t("orgs.door.server_budget_hint"));
    });
}

/// How long the server remembers that an account was erased, and how many of them.
fn draw_erased(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    settings_draft::edit(ui, theme, state, |ui, theme, draft, _| {
        // Erased accounts remembered (BUG-135, the operator's option 2, 2026-10-04): the
        // relay's storage/erased_accounts.rs, culled by these two numbers.
        widgets::subsection_label(ui, theme, t("server_settings.page.erased_title"));
        widgets::glossary_note(ui, theme, "server_settings.page.erased_intro");
        let (ttl_min, ttl_max) = crate::relay::storage::ERASED_ACCOUNTS_TTL_DAYS_RANGE;
        let (cap_min, cap_max) = crate::relay::storage::ERASED_ACCOUNTS_CAP_RANGE;
        widgets::form_row(ui, theme, t("server_settings.page.erased_days_label"), |ui| {
            with_hint(ui, "server_settings.page.erased_days_hint", |ui| int_input(ui, &mut draft.erased_accounts_ttl_days, ttl_min, ttl_max));
        });
        widgets::form_row(ui, theme, t("server_settings.page.erased_cap_label"), |ui| {
            with_hint(ui, "server_settings.page.erased_cap_hint", |ui| int_input(ui, &mut draft.erased_accounts_cap, cap_min, cap_max));
        });
    });
}

/// Roles editor (v0.242, Phase R3 — docs/design/roles-system.md).
/// Lists every role; lets an admin edit capabilities/label/color,
/// create custom roles, and delete custom ones. All changes go to the
/// relay via `role_upsert` / `role_delete`; the relay re-broadcasts
/// `role_list` so the UI + badges + assignment dropdown update live.
fn draw_roles_admin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.roles_title"));
    widgets::glossary_note(ui, theme, "server_settings.page.roles_intro");
    ui.add_space(theme.spacing_sm);

    if state.chat.chat_roles.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.page.roles_waiting"));
        return;
    }

    let roles = state.chat.chat_roles.clone();
    let mut pending_save: Option<crate::relay::storage::RoleDef> = None;
    let mut pending_delete: Option<String> = None;
    // The "Server master" row's Save was pressed: done after the grid, as the other two.
    let mut save_master = false;

    // Aligned columns via egui::Grid (operator #1 — was a per-row
    // ui.horizontal inline flow, so variable-width name/tier segments
    // made every Save/Delete button land at a different x; the rows
    // "stairstepped". A fixed-column Grid aligns every cell by
    // construction. 2026-05-16.
    egui::Grid::new("server_roles")
        .num_columns(13)
        .spacing([theme.spacing_xl, theme.spacing_md])
        .striped(true)
        .show(ui, |ui| {
            // A column title; returns its Response so the short numeric ones can say what they mean.
            let hdr = |ui: &mut egui::Ui, words: &str| -> egui::Response {
                ui.label(
                    RichText::new(words)
                        .size(theme.font_size_small)
                        .color(theme.text_secondary())
                        .strong(),
                )
            };
            hdr(ui, t("server_settings.page.role_col_role"));
            hdr(ui, t("server_settings.page.role_col_color"));
            hdr(ui, t("server_settings.page.role_col_stream"));
            hdr(ui, t("server_settings.page.role_col_upload"));
            hdr(ui, t("server_settings.page.role_col_voice"));
            hdr(ui, t("server_settings.page.role_col_image"));
            hdr(ui, t("server_settings.page.role_col_file"));
            hdr(ui, t("server_settings.page.role_col_edit_ship"));
            hdr(ui, t("server_settings.page.role_col_max_chars")).hint("server_settings.page.role_col_max_chars_hint");
            hdr(ui, t("server_settings.page.role_col_max_upload")).hint("server_settings.page.role_col_max_upload_hint");
            hdr(ui, t("server_settings.page.role_col_kept")).hint("server_settings.page.role_col_kept_hint");
            hdr(ui, "");
            hdr(ui, "");
            ui.end_row();

            // ── Server master row (v0.262.6) ──────────────────────────
            // The 4 server-wide kill-switches used to be a separate
            // "Sharing & policy toggles" checkbox group up in Server
            // policy. The operator (2026-05-16) read that as a DUPLICATE
            // of the per-role Stream/Voice/Image/File columns: "I still
            // see duplicate file sharing areas. One in the old area and
            // another in the new area." They're NOT duplicates (effective
            // = master AND role) but two detached checkbox groups looked
            // redundant. Fix: fold them into THIS table as the top row —
            // same columns as every role — so the master∧capability
            // relationship is visually self-evident. The row's own Save sends
            // these four switches (settings_draft.rs `MASTER`). `Upload` has
            // no server-wide master (legacy general can_upload is per-role
            // only) so that cell is a dash, and so is `Edit ship` (ship homes
            // increment 5: per-role only).
            // Until the server's settings arrive the row shows dashes and no Save:
            // toggles edited over defaults would save them.
            // A dash is "-": the v0.364 em-dash sweep had turned the old one into ", ",
            // which drew a stray comma in every empty cell.
            let known = state.servers.server_settings.clone().zip(settings_draft::page_draft(
                state.servers.server_settings_draft.as_ref(),
                state.servers.server_settings.as_ref(),
            ));
            if known.is_none() {
                ui.label(RichText::new(t("server_settings.page.server_master")).size(theme.font_size_body).color(theme.accent()).strong());
                for _ in 0..12 {
                    ui.label(RichText::new("-").size(theme.font_size_small).color(theme.text_muted()));
                }
                ui.end_row();
            }
            if let Some((ss_cached, mut ss_draft)) = known {
                let dash = |ui: &mut egui::Ui| {
                    ui.label(
                        RichText::new("-")
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                };
                // Col 1 — distinct accent label, no swatch.
                ui.label(
                    RichText::new(t("server_settings.page.server_master"))
                        .size(theme.font_size_body)
                        .color(theme.accent())
                        .strong(),
                );
                // Col 2 — no color.
                dash(ui);
                // Cols 3-7 — the global kill-switches (Upload = dash).
                ui.checkbox(&mut ss_draft.video_streaming_enabled, "").hint("server_settings.page.master_stream_hint");
                dash(ui);
                ui.checkbox(&mut ss_draft.voice_channels_enabled, "").hint("server_settings.page.master_voice_hint");
                ui.checkbox(&mut ss_draft.image_sharing_enabled, "").hint("server_settings.page.master_image_hint");
                ui.checkbox(&mut ss_draft.file_sharing_enabled, "").hint("server_settings.page.master_file_hint");
                // Col 8 — Edit ship has no server-wide switch.
                dash(ui);
                // Cols 9-11 — master has no numeric limits.
                dash(ui);
                dash(ui);
                dash(ui);
                // Col 12 — Save (only when the toggles differ from the
                // live server state, to avoid a no-op broadcast).
                let ss_dirty = settings_draft::edited(&ss_draft, &ss_cached, settings_draft::MASTER);
                ui.add_enabled_ui(ss_dirty, |ui| {
                    if widgets::Button::primary(t("common.save")).hint("server_settings.page.master_save_hint").show(ui, theme) {
                        save_master = true;
                    }
                });
                // Col 13 — cannot delete the master.
                dash(ui);
                ui.end_row();
                // Kept for the next frame.
                state.servers.server_settings_draft = Some(ss_draft);
            }

            for role in &roles {
                let draft = state.chat.roles_drafts
                    .entry(role.id.clone())
                    .or_insert_with(|| role.clone());
                let is_built_in = draft.built_in;

                // Col 1 — swatch + label.
                ui.horizontal(|ui| {
                    let (sw, _) = ui.allocate_exact_size(Vec2::splat(14.0), egui::Sense::hover());
                    ui.painter().rect_filled(sw, 3.0, widgets::role_badge::color(&draft.color).unwrap_or(theme.text_muted()));
                    ui.add_space(theme.spacing_xs);
                    if is_built_in {
                        ui.label(
                            RichText::new(&draft.label)
                                .size(theme.font_size_body)
                                .color(theme.text_primary())
                                .strong(),
                        );
                        ui.label(
                            RichText::new(t("server_settings.page.built_in"))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                    } else {
                        ui.add_sized(
                            Vec2::new(120.0, 22.0),
                            egui::TextEdit::singleline(&mut draft.label),
                        ).hint("server_settings.page.role_label_box_hint");
                    }
                });
                // Col 2 — color hex.
                ui.add_sized(
                    Vec2::new(84.0, 22.0),
                    egui::TextEdit::singleline(&mut draft.color).hint_text("#RRGGBB"), // i18n-exempt: a colour code's shape, the same in every language
                ).hint("server_settings.page.role_color_box_hint");
                // Cols 3-7 — capabilities (header names them, no inline labels).
                ui.checkbox(&mut draft.can_stream, "").hint("server_settings.page.role_stream_hint");
                ui.checkbox(&mut draft.can_upload, "").hint("server_settings.page.role_upload_hint");
                ui.checkbox(&mut draft.can_voice, "").hint("server_settings.page.role_voice_hint");
                ui.checkbox(&mut draft.can_image_share, "").hint("server_settings.page.role_image_hint");
                ui.checkbox(&mut draft.can_file_share, "").hint("server_settings.page.role_file_hint");
                // Col 8 — Edit ship: the ship-editing rank (ship homes
                // increment 5), building in the ship's shared spaces.
                ui.checkbox(&mut draft.can_edit_ship, "").hint("server_settings.page.role_edit_ship_hint");
                // Cols 9-11 — per-role numeric limits (R4: owned by the
                // role, editable on EVERY role incl. built-ins; the old
                // base_tier column is gone — it's now just a prefill
                // convenience in the add-role form).
                with_hint(ui, "server_settings.page.role_max_chars_hint", |ui| int_input(ui, &mut draft.max_chars, 1, 1_000_000));
                with_hint(ui, "server_settings.page.role_max_upload_hint", |ui| int_input(ui, &mut draft.max_upload_mb, 1, 10_000));
                with_hint(ui, "server_settings.page.role_kept_hint", |ui| int_input(ui, &mut draft.max_uploads_kept, 1, 1_000));
                // Col 12 — Save.
                if widgets::Button::primary(t("common.save")).hint("server_settings.page.role_save_hint").show(ui, theme) {
                    pending_save = Some(draft.clone());
                }
                // Col 13 — Delete (custom only; built-ins emit a placeholder
                // so the striped rows stay rectangular).
                if !is_built_in {
                    if widgets::Button::danger(t("common.delete")).hint("server_settings.page.role_delete_hint").show(ui, theme) {
                        pending_delete = Some(draft.id.clone());
                    }
                } else {
                    ui.label("");
                }
                ui.end_row();
            }
        });

    // Each role's upload limits, beside the per-file limit: the same working copies, one Save.
    if let Some(role) = role_limits::draw(ui, theme, state) {
        pending_save = Some(role);
    }

    // ── Add a custom role ──
    ui.add_space(theme.spacing_md);
    widgets::body_hint(ui, theme, t("server_settings.page.new_role_title"));
    ui.add_space(theme.spacing_xs);
    let mut create_clicked = false;
    {
        let nr = &mut state.chat.new_role_draft;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add_sized(Vec2::new(90.0, 22.0),
                egui::TextEdit::singleline(&mut nr.id).hint_text(t("server_settings.page.new_role_id_placeholder")))
                .hint("server_settings.page.new_role_id_hint");
            ui.add_sized(Vec2::new(110.0, 22.0),
                egui::TextEdit::singleline(&mut nr.label).hint_text(t("server_settings.page.new_role_label_placeholder")))
                .hint("server_settings.page.role_label_box_hint");
            ui.add_sized(Vec2::new(80.0, 22.0),
                egui::TextEdit::singleline(&mut nr.color).hint_text("#RRGGBB")) // i18n-exempt: a colour code's shape, the same in every language
                .hint("server_settings.page.role_color_box_hint");
            ui.checkbox(&mut nr.can_stream, t("server_settings.page.new_role_stream")).hint("server_settings.page.role_stream_hint");
            ui.checkbox(&mut nr.can_upload, t("server_settings.page.new_role_upload")).hint("server_settings.page.role_upload_hint");
            ui.checkbox(&mut nr.can_voice, t("server_settings.page.new_role_voice")).hint("server_settings.page.role_voice_hint");
            ui.checkbox(&mut nr.can_image_share, t("server_settings.page.new_role_image")).hint("server_settings.page.role_image_hint");
            ui.checkbox(&mut nr.can_file_share, t("server_settings.page.new_role_file")).hint("server_settings.page.role_file_hint");
            ui.checkbox(&mut nr.can_edit_ship, t("server_settings.page.new_role_edit_ship")).hint("server_settings.page.role_edit_ship_hint");
            // Per-role numeric limits (R4) — directly editable.
            ui.label(RichText::new(t("server_settings.page.new_role_chars")).size(theme.font_size_small).color(theme.text_muted()));
            with_hint(ui, "server_settings.page.role_max_chars_hint", |ui| int_input(ui, &mut nr.max_chars, 1, 1_000_000));
            ui.label(RichText::new("MB").size(theme.font_size_small).color(theme.text_muted())); // i18n-exempt: the unit symbol MB
            with_hint(ui, "server_settings.page.role_max_upload_hint", |ui| int_input(ui, &mut nr.max_upload_mb, 1, 10_000));
            ui.label(RichText::new(t("server_settings.page.new_role_kept")).size(theme.font_size_small).color(theme.text_muted()));
            with_hint(ui, "server_settings.page.role_kept_hint", |ui| int_input(ui, &mut nr.max_uploads_kept, 1, 1_000));
            // base_tier is no longer a runtime indirection (R4); this
            // dropdown is a one-tap PREFILL of the historical preset
            // numbers into the three fields above (then fine-tune).
            egui::ComboBox::from_id_salt("new_role_prefill")
                .selected_text(t("server_settings.page.new_role_prefill"))
                .show_ui(ui, |ui| {
                    // (base tier id, its words, max chars, max upload MB, uploads kept)
                    for (tier, words, c, mb, k) in [
                        ("unverified", t("server_settings.page.prefill_unverified"), 280, 5, 4),
                        ("verified", t("server_settings.page.prefill_verified"), 1000, 25, 20),
                        ("mod", t("server_settings.page.prefill_mod"), 4000, 100, 100),
                        ("admin", t("server_settings.page.prefill_admin"), 10000, 500, 500),
                    ] {
                        if ui.selectable_label(false, words).hint("server_settings.page.prefill_item_hint").clicked() {
                            nr.base_tier = tier.to_string();
                            nr.max_chars = c;
                            nr.max_upload_mb = mb;
                            nr.max_uploads_kept = k;
                            role_limits::prefill(nr, tier);
                        }
                    }
                })
                .response
                .hint("server_settings.page.new_role_prefill_hint");
            if widgets::Button::primary(t("server_settings.page.create")).hint("server_settings.page.new_role_create_hint").show(ui, theme) {
                create_clicked = true;
            }
        });
    }

    // Apply pending actions after the immutable `roles` borrow ends.
    if let Some(role) = pending_save {
        send_role_upsert(state, &role);
        state.chat.roles_drafts.remove(&role.id); // re-seed from fresh role_list
    }
    if save_master {
        settings_draft::save(state, settings_draft::MASTER);
    }
    if let Some(id) = pending_delete {
        if let Some(ref client) = state.chat.ws_client {
            if client.is_connected() {
                client.send(&serde_json::json!({ "type": "role_delete", "id": id }).to_string());
            }
        }
        state.chat.roles_drafts.remove(&id);
    }
    if create_clicked {
        let nr = state.chat.new_role_draft.clone();
        let id_ok = !nr.id.trim().is_empty()
            && nr.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if id_ok && !nr.label.trim().is_empty() {
            send_role_upsert(state, &nr);
            // Reset the form (keep sensible defaults).
            state.chat.new_role_draft = {
                let mut r = crate::relay::storage::RoleDef::default();
                r.id = String::new();
                r.label = String::new();
                r.color = "#7E57C2".to_string();
                r.trust_level = 1;
                r.built_in = false;
                r.can_upload = true;
                r.can_voice = true;
                r.base_tier = "verified".to_string();
                r.sort_order = 50;
                r
            };
        } else {
            state.servers.server_settings_status = StatusLine::problem(t("server_settings.page.status_role_invalid"));
        }
    }
}

/// Server Settings → Services (v0.262.16, docs/design/services-toggles.md).
///
/// One cohesive table per backing OS daemon: the SOFT feature gate (a
/// `server_settings` bool the relay reads at runtime — instant, no
/// restart) plus the OPTIONAL hard daemon Start/Stop so the operator
/// reclaims resources without SSHing the VPS. The soft switch has a Save of
/// its own (settings_draft.rs `SERVICES`). Daemon control goes through the
/// tightly-allowlisted relay bridge (`crate::relay::services`) via
/// `service_control`.
fn draw_services_admin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.services_title"));
    widgets::glossary_note(ui, theme, "server_settings.page.services_intro");
    ui.add_space(theme.spacing_sm);

    // Until the server's settings arrive the soft gates show dashes and cannot be saved, while the
    // daemon controls, which do not use them, work as usual.
    let mut draft = settings_draft::page_draft(state.servers.server_settings_draft.as_ref(), state.servers.server_settings.as_ref());
    if draft.is_none() {
        widgets::body_hint(ui, theme, t("server_settings.page.services_waiting"));
    }

    let services = state.servers.service_state.clone();
    if services.is_empty() {
        widgets::body_hint(ui, theme, t("server_settings.page.services_no_status"));
    }

    let mut pending: Option<(String, &'static str)> = None;
    let mut refresh = false;

    egui::Grid::new("server_services")
        .num_columns(5)
        .spacing([theme.spacing_xl, theme.spacing_md])
        .striped(true)
        .show(ui, |ui| {
            let hdr = |ui: &mut egui::Ui, words: &str| {
                ui.label(
                    RichText::new(words)
                        .size(theme.font_size_small)
                        .color(theme.text_secondary())
                        .strong(),
                );
            };
            hdr(ui, t("server_settings.page.svc_col_service"));
            hdr(ui, t("server_settings.page.svc_col_feature"));
            hdr(ui, t("server_settings.page.svc_col_daemon"));
            hdr(ui, "");
            hdr(ui, "");
            ui.end_row();

            for svc in &services {
                // The row's name in our words; the relay's own label for a row we have no words for.
                let name = match svc.id.as_str() {
                    "p2p" => t("server_settings.page.svc_p2p_name").to_string(),
                    _ => svc.label.clone(),
                };
                ui.label(
                    RichText::new(name)
                        .size(theme.font_size_body)
                        .color(theme.text_primary()),
                );
                // Soft gate → the shared draft field for this service.
                match (svc.id.as_str(), draft.as_mut()) {
                    ("p2p", Some(draft)) => { ui.checkbox(&mut draft.p2p_distribution_enabled, "").hint("server_settings.page.svc_p2p_hint"); }
                    _ => {
                        // A dash for "no switch": the v0.364 em-dash sweep had turned the old one into ", ".
                        ui.label(
                            RichText::new("-")
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                    }
                }
                // A program this server does not have (BUG-555): said in words, nothing to start or
                // stop. Since the August 2026 rebuild that is the release seeder on our servers.
                if !svc.daemon_installed {
                    ui.label(
                        RichText::new(t("server_settings.page.svc_not_installed"))
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                    ui.label("");
                    ui.label("");
                    ui.end_row();
                    continue;
                }
                // Live daemon status (from the relay's snapshot).
                let (txt, col) = if svc.daemon_active {
                    (t("server_settings.page.svc_running"), theme.success())
                } else {
                    (t("server_settings.page.svc_stopped"), theme.text_muted())
                };
                let boots = if svc.daemon_enabled { t("server_settings.page.svc_yes") } else { t("server_settings.page.svc_no") };
                ui.label(
                    RichText::new(tf("server_settings.page.svc_state", &[("state", &txt), ("boots", &boots)]))
                    .size(theme.font_size_small)
                    .color(col),
                );
                if widgets::Button::secondary(t("server_settings.page.svc_start")).hint("server_settings.page.svc_start_hint").show(ui, theme) {
                    pending = Some((svc.id.clone(), "start"));
                }
                if widgets::Button::danger(t("server_settings.page.svc_stop")).hint("server_settings.page.svc_stop_hint").show(ui, theme) {
                    pending = Some((svc.id.clone(), "stop"));
                }
                ui.end_row();
            }
        });

    if draft.is_some() {
        state.servers.server_settings_draft = draft;
    }

    ui.add_space(theme.spacing_sm);
    settings_draft::changed_underneath_note(ui, theme, state, settings_draft::SERVICES);
    ui.horizontal(|ui| {
        ui.add_enabled_ui(settings_draft::unsaved(state, settings_draft::SERVICES), |ui| {
            if widgets::Button::primary(t("server_settings.page.save_toggles")).hint("server_settings.page.save_toggles_hint").show(ui, theme) {
                settings_draft::save_and_say(ui, state, settings_draft::SERVICES, "server_settings.page.toast_toggles_sent");
            }
        });
        ui.add_space(theme.spacing_sm);
        if widgets::Button::secondary(t("server_settings.page.refresh_status"))
            .hint("server_settings.page.refresh_status_hint")
            .show(ui, theme)
        {
            refresh = true;
        }
    });

    if let Some((svc, action)) = pending {
        send_service_control(state, &svc, action);
    }
    if refresh {
        send_service_control(state, "", "refresh");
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

/// Send a `role_upsert` WS message for the given role definition.
fn send_role_upsert(state: &GuiState, role: &crate::relay::storage::RoleDef) {
    if let Some(ref client) = state.chat.ws_client {
        if client.is_connected() {
            // Serialize the RoleDef (its serde shape matches the relay's).
            // The whole role, its five upload limits included (role_limits.rs).
            client.send(&role_limits::upsert_frame(role).to_string());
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

/// One cell of a Server Settings table row (the Members table's erase action, admin_erase.rs): exactly `width`
/// wide and [`ROW_H`] tall whatever it holds, laid out left to right and centred up and down, so the next cell
/// starts at the same place in every row and in the titles' row (2026-12-19). egui's `add_sized` and
/// `allocate_ui_with_layout` both grow a cell to fit what is in it.
fn row_cell<R>(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let (_, rect) = ui.allocate_space(Vec2::new(width, ROW_H));
    let mut cell = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(Layout::left_to_right(Align::Center)));
    add(&mut cell)
}

// ── Members ─────────────────────────────────────────────────────────────────

/// Everybody on this server, with their role. Mute, Kick, Ban and Promote act on the name typed above the
/// list (or from a name's menu in Chat); the one action of a row is an admin's "Erase their data" (10i,
/// `admin_erase`).
fn draw_members(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.members_title"));
    widgets::body_hint(ui, theme, t("server_settings.page.members_intro"));
    ui.add_space(theme.spacing_md);
    // The erase sent and not answered yet, or the server's receipt (10i).
    admin_erase::draw_receipt(ui, theme, state);

    // The search box: the server looks through all of its members (found 2026-10-10: "Erase their data"
    // stopped at the 50th).
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("server_settings.page.find_label")).size(theme.font_size_small).color(theme.text_secondary()));
        ui.add(
            egui::TextEdit::singleline(&mut state.identity.admin_erase.member_search)
                .desired_width(260.0)
                .hint_text(t("server_settings.page.find_placeholder")),
        ).hint("server_settings.page.find_hint");
    });
    ui.add_space(theme.spacing_xs);

    // Header
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let cols = [
            (t("server_settings.page.member_col_name"), 160.0),
            (t("server_settings.page.member_col_did"), 200.0),
            (t("server_settings.page.member_col_role"), 90.0),
            (t("server_settings.page.member_col_joined"), 110.0),
            (t("server_settings.page.member_col_actions"), 200.0),
        ];
        for (label, w) in cols {
            ui.add_sized(
                Vec2::new(w, ROW_H),
                egui::Label::new(RichText::new(label).color(theme.text_muted()).strong().size(theme.font_size_small)),
            );
        }
    });

    ui.separator();

    // The server's members (online and offline), a hundred at a time, with each one's role, which
    // decides where "Erase their data" is offered (10i).
    let viewer_role = current_user_role(state);
    let search = state.identity.admin_erase.member_search.clone();
    member_rows::shows(state, &search);
    let found = member_rows::listed(state, &search);
    if found.is_empty() {
        ui.add_space(theme.spacing_md);
        let words = if member_rows::waiting(state, &search) {
            t("common.loading")
        } else if search.trim().is_empty() {
            t("server_settings.page.members_none")
        } else {
            t("server_settings.page.members_no_match")
        };
        ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()).italics());
    } else {
        for member in &found {
            let (name, role) = (&member.name, &member.role);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.add_sized(
                    Vec2::new(160.0, ROW_H),
                    crate::gui::widgets::emoji::Label::new(RichText::new(name).color(theme.text_primary())),
                );
                ui.add_sized(
                    Vec2::new(200.0, ROW_H),
                    // The part of their DID after `did:hum:`, which is what the list has them under.
                    egui::Label::new(RichText::new(&member.id).monospace().color(theme.text_muted()).size(theme.font_size_small)),
                );
                ui.add_sized(
                    Vec2::new(90.0, ROW_H),
                    egui::Label::new(RichText::new(role_label(role)).color(theme.text_secondary()).size(theme.font_size_small)),
                );
                ui.add_sized(
                    Vec2::new(110.0, ROW_H),
                    // A dash for "not known": the v0.364 em-dash sweep had turned the old one into ", ".
                    egui::Label::new(RichText::new("-").color(theme.text_muted()).size(theme.font_size_small)),
                );
                admin_erase::draw_row_action(ui, theme, state, &viewer_role, member);
            });
        }
        crate::gui::pages::chat::end_of_list(ui, state);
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

/// Send a slash command via the existing chat WebSocket. Server processes
/// `/kick`, `/ban`, `/lockdown`, `/channel-*`, `/mod`, `/verify`, etc.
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
        "member" | "" => t("server_settings.page.role_member").into(),
        other => other.to_string(),
    }
}

/// The status line after a slash command is sent: "Sent: /mute ann".
fn sent_line(command: &str) -> String {
    tf("server_settings.page.status_sent", &[("command", &command)])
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
    use crate::relay::storage::RoleDef;

    /// One headless frame of the Roles editor in a plain panel wide enough for all thirteen
    /// columns, with `events`.
    fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(2400.0, 900.0))),
            events,
            ..Default::default()
        };
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_roles_admin(ui, theme, state)));
        })
    }

    /// Click at `pos` the way a person does (move, press, release: egui's three frames).
    fn click_at(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, pos: egui::Pos2) {
        let m = egui::Modifiers::default();
        frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    }

    /// THE SHIP-EDITING RANK IS IN THE ROLES GRID (ship homes increment 5): the grid draws an
    /// "Edit ship" column, and ticking a role's box in it, the way an admin does, gives that role
    /// the rank in the draft its Save sends (`role_upsert`), and ticking it again takes it away.
    /// The "Add a custom role" form has the box too. The box has no label of its own, like every
    /// capability box in the grid, so it is found under its column's header, in its role's row
    /// (egui's grid puts every cell at the left of its column, centred in its row).
    ///
    /// Seen red 2026-10-05 with the row's checkbox left out (the header drawn): "ticking the box
    /// gives the role the rank in its draft / left: Some(false) / right: Some(true)".
    #[test]
    fn the_roles_grid_has_an_edit_ship_column_whose_box_changes_the_role() {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.chat.chat_roles = vec![RoleDef {
            id: "verified".into(),
            label: "Verified".into(),
            color: "#4FC3F7".into(),
            trust_level: 1,
            built_in: true,
            ..Default::default()
        }];
        // Two frames: the grid sizes its columns from the frame before.
        frame(&ctx, &theme, &mut state, Vec::new());
        let out = frame(&ctx, &theme, &mut state, Vec::new());
        let column = find_text_in_shapes(&out.shapes, t("server_settings.page.role_col_edit_ship")).expect("the Edit ship column is drawn").rect;
        let row = find_text_in_shapes(&out.shapes, "Verified").expect("the role's row is drawn").rect;
        let the_box = egui::pos2(column.left() + 7.0, row.center().y);

        click_at(&ctx, &theme, &mut state, the_box);
        let ticked = state.chat.roles_drafts.get("verified").map(|d| d.can_edit_ship);
        assert_eq!(ticked, Some(true), "ticking the box gives the role the rank in its draft");
        click_at(&ctx, &theme, &mut state, the_box);
        let ticked = state.chat.roles_drafts.get("verified").map(|d| d.can_edit_ship);
        assert_eq!(ticked, Some(false), "ticking it again takes the rank away");

        let out = frame(&ctx, &theme, &mut state, Vec::new());
        let add = find_text_in_shapes(&out.shapes, t("server_settings.page.new_role_edit_ship")).expect("the add-a-role form has the box").rect.center();
        click_at(&ctx, &theme, &mut state, add);
        assert!(state.chat.new_role_draft.can_edit_ship, "ticking it in the add-a-role form gives the new role the rank");
    }

    /// One headless frame of the Members topic, tall enough for every row it draws.
    fn members_frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> egui::FullOutput {
        members_frame_with(ctx, theme, state, Vec::new())
    }

    fn members_frame_with(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1400.0, 6000.0))), events, ..Default::default() };
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_members(ui, theme, state)));
        })
    }

    /// ANY MEMBER CAN BE REACHED (the 2026-10-10 review, item 3): the list goes on as its end comes near, a hundred
    /// at a time, and its search box has the server look through everybody, so "Erase their data" reaches the
    /// 9,000th member as it does the first. (Until 2026-12-24 the app was sent everybody and drew the first 50.)
    /// Seen red 2026-10-10 with the search ignored: "the search finds them" failed.
    #[test]
    fn the_member_list_finds_anyone_past_the_rows_it_draws() {
        use crate::engine::member_rows::{id_of, on_key, on_page, pump};
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.profile.profile_public_key = "a".repeat(64);
        state.chat.chat_users.push(crate::gui::ChatUser { name: "Me".into(), public_key: "a".repeat(64), role: "admin".into(), status: "online".into() });
        let (client, sent) = crate::net::ws_client::WsClient::recording();
        state.chat.ws_client = Some(client);
        state.chat.ws_identified = true;
        let key = |i: u32| format!("{i:08x}").repeat(8);
        let page = |search: &str, from: usize, who: std::ops::Range<u32>, more: bool| {
            let rows: Vec<_> = who.map(|i| serde_json::json!({ "id": id_of(&key(i)), "name": format!("Walker {i:04}") })).collect();
            serde_json::json!({ "type": "members_page", "search": search, "from": from, "rows": rows, "more": more, "total": 9_001, "online": 1 })
        };
        // What the app asks of the list after a frame of it (its other questions left out).
        let asks = |state: &mut GuiState, at: std::time::Instant| -> Vec<(String, u64)> {
            pump(state, at);
            let said = sent.try_iter().map(|s| serde_json::from_str::<serde_json::Value>(&s).unwrap());
            said.filter(|m| m["type"] == "members_list").map(|m| (m["search"].as_str().unwrap().to_string(), m["from"].as_u64().unwrap())).collect()
        };
        let now = std::time::Instant::now;
        members_frame(&ctx, &theme, &mut state);
        assert_eq!(asks(&mut state, now()), [(String::new(), 0)]);
        on_page(&mut state, &page("", 0, 0..100, true));
        let out = members_frame(&ctx, &theme, &mut state);
        assert!(find_text_in_shapes(&out.shapes, "Walker 0099").is_some(), "the hundred that came are drawn");
        assert_eq!(asks(&mut state, now()), [(String::new(), 100)], "and with their end on the screen the next are asked for");

        state.identity.admin_erase.member_search = " walker 8999 ".into();
        members_frame(&ctx, &theme, &mut state);
        assert_eq!(asks(&mut state, now() + std::time::Duration::from_secs(1)), [("walker 8999".to_string(), 0)]);
        on_page(&mut state, &page("walker 8999", 0, 8999..9000, false));
        let out = members_frame(&ctx, &theme, &mut state);
        let action = find_text_in_shapes(&out.shapes, crate::net::admin_erase::action_label()).expect("with Erase their data on the row").rect.center();
        assert!(find_text_in_shapes(&out.shapes, "Walker 8999").is_some(), "the search finds them");
        assert!(find_text_in_shapes(&out.shapes, "Walker 0000").is_none(), "and only them");

        // Their whole key is not here until it is needed: the click asks for it, and the confirm opens with it.
        let m = egui::Modifiers::default();
        let press = |pressed| egui::Event::PointerButton { pos: action, button: egui::PointerButton::Primary, pressed, modifiers: m };
        members_frame_with(&ctx, &theme, &mut state, vec![egui::Event::PointerMoved(action)]);
        members_frame_with(&ctx, &theme, &mut state, vec![press(true)]);
        members_frame_with(&ctx, &theme, &mut state, vec![press(false)]);
        assert!(state.identity.admin_erase.confirm.is_none());
        on_key(&mut state, &serde_json::json!({ "type": "member_key", "id": id_of(&key(8999)), "public_key": key(8999) }));
        let confirm = state.identity.admin_erase.confirm.clone().expect("the confirm opens");
        assert_eq!((confirm.target, confirm.name.as_str()), (key(8999), "Walker 8999"));

        state.identity.admin_erase.member_search = "nobody".into();
        members_frame(&ctx, &theme, &mut state);
        asks(&mut state, now() + std::time::Duration::from_secs(1));
        on_page(&mut state, &page("nobody", 0, 0..0, false));
        let out = members_frame(&ctx, &theme, &mut state);
        assert!(find_text_in_shapes(&out.shapes, t("server_settings.page.members_no_match")).is_some(), "nothing found says so");
    }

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
