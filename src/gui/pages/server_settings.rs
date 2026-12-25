//! Server and group settings page.
//!
//! Reached from the cog menu on the server row or on a group row in the
//! chat sidebar. Two tabs:
//!
//! - **Overview** — three role-tiered sections color-coded the same way
//!   the nav bar groups pages:
//!     - USER (red) — visible to everyone: identity info, profile shortcut,
//!       notification preferences, invite, disconnect.
//!     - MODERATOR (green) — visible to mods + admins: target user actions
//!       (mute/unmute/kick), channel moderation (pin), reports review.
//!     - ADMIN (blue) — visible to admins only: registration / invites,
//!       full channel spreadsheet (create / edit / delete inline), user
//!       management (verify / promote / ban).
//! - **Members** — server / group roster with role + actions.
//!
//! Channels editor + reports surface used to be their own tabs. Operator
//! 2026-05-08: merged into Overview so admins / mods don't have to tab-hop.
//! Channels live in the Admin section. Reports live in the Mod section.
//!
//! Action buttons send WebSocket messages (typed `channel_update`,
//! `channel_delete`, etc.) where supported, otherwise slash commands
//! through the chat channel — the relay's slash-command processor
//! (`/kick`, `/ban`, `/lockdown`, etc.) does the actual server-side work.

use egui::{Align, Color32, Layout, RichText, Vec2};

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::{with_hint, Hint as _};
use crate::gui::{GuiPage, GuiState};
use crate::gui::areas::servers::StatusLine;
// Every word on this page comes from data/i18n/en.json by key (server_settings.page.*).
use humanity_core::i18n::{fill, t, t_marked, tf, tn};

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

/// An admin erases another person's data (10i, 2026-10-10): the Members tab's "Erase their data",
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

/// Section identity colors — match the nav bar grouping in escape_menu.rs.
/// theme-exempt: these encode the privilege tier (red/green/blue) and are
/// referenced by both `widgets::tinted_section` calls AND the design
/// language documentation. Editing means a tier semantic change, not a
/// theme change. (Same convention as nav category colors.)
// Section tier colors now come from theme tokens (nav_legacy_red / success /
// nav_legacy_blue) at the call sites, so the app theme can restyle them.

/// Shared cell height for the channel spreadsheet — used by EVERY cell
/// (text edits, checkboxes, Save/Delete/Create buttons) so the row reads
/// as one consistent line. Operator bug 2026-05-08: Save/Delete buttons
/// were rendering at theme.button_height (36) while text edits sat at 22,
/// making the row visually ragged. Picking 26 gives a tight spreadsheet
/// feel without buttons looking cramped.
const CHANNEL_ROW_H: f32 = 26.0;

/// The Channels table's columns, in order: Name, Who can read, Who can post, Voice, Federated,
/// Longest line, then each row's Delete, Up and Down (the titles' one Save sits over those three).
/// A channel's description is a box as wide as the whole table on a line of its own under the row
/// (2026-12-23: as a column it made the table 170 points wider than the page's column, Save, Up and
/// Down past its edge).
/// Their widths come from [`channel_columns`], shared by the titles and every row so they line up
/// (bug fix 2026-05-04: the titles' labels collapsed to their words' width while the rows' widgets
/// did not, so the columns drifted; again 2026-12-19: a picker wider than its column).
const CHANNEL_COLS: usize = 9;
/// The Name column's width, and the new channel's description: text boxes, as wide as typing in them needs.
const CHANNEL_NAME_W: f32 = 144.0;
const CHANNEL_DESCRIPTION_W: f32 = 200.0;
/// The box for the heading a room stands under: one short line.
const CHANNEL_HEADING_W: f32 = 160.0;
/// The Voice and Federated columns' least width: a centred tick under its title.
const CHANNEL_TICK_W: f32 = 60.0;
/// The gap between two cells of the Channels table.
const CHANNEL_GAP: f32 = 4.0;
/// The painted icon before the Who can post and Federated titles, in points.
const CHANNEL_TITLE_ICON: f32 = 16.0;

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(widgets::page_frame(theme))
        .show(root, |ui| {
            // The shared column, so every section, the tab row and the Members list are one width (the
            // operator, 2026-05-08: sections of different widths read as a layout bug).
            widgets::single_column::scroll(
                ui, theme, "server_settings_page", state.prefs.settings.reduce_motion,
                |ui| {
                    draw_header(ui, theme, state);
                    ui.add_space(theme.spacing_md);

                    let role = current_user_role(state);
                    // "moderator" too: the relay accepts both spellings (reports.rs, api.rs,
                    // relay.rs), and a moderator spelled that way could not see Reports (2026-10-09).
                    let is_mod   = crate::net::roles::is_staff_role(&role);
                    let is_admin = crate::net::roles::is_admin_role(&role);

                    draw_tab_bar(ui, theme, state, is_mod);
                    ui.add_space(theme.spacing_md);

                    match state.servers.server_settings_tab {
                        0 => {
                            owner::draw_claim(ui, theme, state); // only while the server has no owner
                            owner::draw_check(ui, theme, state); // a change waiting for this device to check the copies
                            operator::draw(ui, theme, state, &role); // who runs this server, for everyone; the owner's form
                            draw_user_section(ui, theme, state, &role);
                            ui.add_space(theme.spacing_lg);
                            if is_mod {
                                draw_mod_section(ui, theme, state);
                                ui.add_space(theme.spacing_lg);
                            }
                            if is_admin {
                                draw_admin_section(ui, theme, state, &role);
                                ui.add_space(theme.spacing_lg);
                            }
                        }
                        1 => draw_members_tab(ui, theme, state, is_mod),
                        _ => state.servers.server_settings_tab = 0,
                    }

                    if !state.servers.server_settings_status.is_empty() {
                        draw_status_banner(ui, theme, &state.servers.server_settings_status);
                        ui.add_space(theme.spacing_md);
                    }

                    ui.add_space(theme.spacing_xl);
                });
        }));
    // The Members tab's erase confirm (10i), a window over the page while it is open.
    admin_erase::draw_confirm(ctx, theme, state);
}

/// The line about the last thing done or refused, in the banner its writer chose (BUG-527: never
/// chosen from its words).
fn draw_status_banner(ui: &mut egui::Ui, theme: &Theme, status: &StatusLine) {
    widgets::alert(ui, theme, status.kind, &status.text);
}

/// Tab bar — Overview + Members. Channels and Reports merged into
/// Overview (admin and mod sections respectively) per operator 2026-05-08
/// to reduce tab-hopping.
fn draw_tab_bar(
    ui: &mut egui::Ui,
    theme: &Theme,
    state: &mut GuiState,
    is_mod: bool,
) {
    ui.horizontal(|ui| {
        // (words, hint key, tab index, shown)
        let tabs: &[(&str, &'static str, u8, bool)] = &[
            (t("server_settings.page.tab_overview"), "server_settings.page.tab_overview_hint", 0, true),
            (t("server_settings.page.tab_members"),  "server_settings.page.tab_members_hint",  1, is_mod),
        ];
        for (label, hint, idx, enabled) in tabs {
            if !*enabled { continue; }
            let active = state.servers.server_settings_tab == *idx;
            if widgets::Button::secondary(*label).active(active).hint(*hint).show(ui, theme) {
                state.servers.server_settings_tab = *idx;
            }
        }
    });
}

// ── Header ──────────────────────────────────────────────────────────────────

fn draw_header(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.add_space(theme.spacing_lg);
    // Back button — centered at the top of the page so users always
    // know where to find it. Operator 2026-05-08: "have the back to chat
    // button at the top middle so the go back button is always in a
    // predictable place." Same UX pattern as Esc, just clickable.
    ui.vertical_centered(|ui| {
        if widgets::Button::secondary(t("server_settings.page.back"))
            .hint("server_settings.page.back_hint")
            .show(ui, theme)
        {
            // Back out to the page this one was opened from (Escape's rule,
            // gui/history.rs `back_out`) — that's the "previous page" the user
            // expects. Otherwise fall back to Chat as the canonical home for
            // this page.
            if !state.back_out() {
                state.go(GuiPage::Chat, crate::gui::How::Beside);
            }
            state.servers.server_settings_status.clear();
        }
    });
    ui.add_space(theme.spacing_md);

    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        ui.label(
            RichText::new(t("server_settings.page.title"))
                .size(theme.font_size_small)
                .color(theme.accent())
                .strong(),
        );
        ui.add_space(theme.spacing_sm);
        let (scope_label, target_id) = resolve_scope(state);
        ui.label(
            RichText::new(scope_label)
                .size(theme.font_size_title)
                .color(theme.text_primary())
                .strong(),
        );
        if !target_id.is_empty() {
            ui.label(
                RichText::new(target_id)
                    .size(theme.font_size_small)
                    .color(theme.text_muted())
                    .monospace(),
            );
        }
    });
}

// ── User Section ────────────────────────────────────────────────────────────

fn draw_user_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, role: &str) {
    widgets::tinted_section(ui, theme, t("server_settings.page.section_user"), theme.nav_legacy_red(), |ui, theme| {
        widgets::body_hint(ui, theme, t("server_settings.page.user_intro"));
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
        kv_row(ui, theme, t("server_settings.page.your_role"), role_label(role));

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
    });
}

// ── Mod Section ─────────────────────────────────────────────────────────────

fn draw_mod_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::tinted_section(ui, theme, t("server_settings.page.section_mod"), theme.success(), |ui, theme| {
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

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Muted users (v0.246): list + per-row Unmute ──
        draw_muted_admin(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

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

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Reports (step D, 2026-10-09): the open and decided lists with their evidence and the
        // decision buttons, in server_settings/reports.rs. It replaced a "View reports" button
        // that typed /reports into the chat. ──
        let is_admin = crate::net::roles::is_admin_role(&current_user_role(state));
        reports::draw(ui, theme, state, is_admin);
        ui.add_space(theme.spacing_sm);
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

        // ── Held copies (hide and keep, 2026-11-20): admins only, in server_settings/held.rs. ──
        if is_admin {
            ui.add_space(theme.spacing_md);
            ui.separator();
            ui.add_space(theme.spacing_sm);
            held::draw(ui, theme, state);
            owner::draw_owner(ui, theme, state); // the owner's handover and successor
        }
    });
}

// The Federation panel moved to server_settings/federation.rs (2026-10-22), rebuilt on the
// server's action registry.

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

// ── Admin Section ───────────────────────────────────────────────────────────

fn draw_admin_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, role: &str) {
    widgets::tinted_section(ui, theme, t("server_settings.page.section_admin"), theme.nav_legacy_blue(), |ui, theme| {
        widgets::body_hint(ui, theme, t("server_settings.page.admin_intro"));
        ui.add_space(theme.spacing_sm);
        // The admin console's answers (alerts, federation, every action, the log) come in here.
        admin_api::drain(state, ui.ctx());

        // ── System health (v0.720): read-only live snapshot ──
        draw_system_health_admin(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Alert channels (2026-10-22): where this server's warnings go ──
        alerts::draw(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Flood defense (2026-11-27): the reserved room, allowances by role, the puzzle ──
        flood::draw(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── The line for the shared world (2026-12-23): how many at once, how the rest wait ──
        world_line::draw(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Traffic this month (2026-12-23): what the host allows, what is used, how long it lasts ──
        traffic::draw(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Homes on the ship (2026-12-24): open or not, and how long one is kept once the ship is full ──
        homes::draw(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Backups (v0.938): list + back-up-now ──
        draw_backups_admin(ui, theme, state);
        ui.add_space(theme.spacing_md);
        // ── Continuous backup (2026-10-22): every change, within seconds, to a place you choose ──
        continuous_backup::draw(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Registration ──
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

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Channels (full spreadsheet, merged from former Channels tab) ──
        draw_channels_admin(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Server policy (v0.200.0): per-role limits, sharing toggles ──
        draw_server_policy_admin(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── The Files page (Media until 2026-10-19): one line pointing to its Admin tab (Media round 5, 2026-10-12) ──
        // Who sees it, its space, categories, suggestions and the meter moved there whole
        // (pages/files/admin.rs); "Open them" lands on the Media page with Admin selected.
        widgets::subsection_label(ui, theme, t("server_settings.page.files_title"));
        ui.horizontal_wrapped(|ui| {
            widgets::body_hint(ui, theme, crate::gui::pages::files::admin::pointer_line());
            if widgets::Button::secondary(t("server_settings.page.files_open")).hint("server_settings.page.files_open_hint").show(ui, theme) {
                crate::gui::pages::files::open_admin_tab(state);
            }
        });

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Roles (v0.242, Phase R3): create/edit/delete custom roles ──
        draw_roles_admin(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Services (v0.262.16): soft feature gate + OS-daemon control ──
        draw_services_admin(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── User management ──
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

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Banned users (v0.245): list + per-row Unban ──
        draw_banned_admin(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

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

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Federation (v0.722; on the action registry since 2026-10-22) ──
        federation::draw(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Game world bans (v0.479): folded in from the former dedicated Game
        // Server settings page. STRUCTURALLY SEPARATE from the chat "Banned users" panel
        // above (its own table + disclaimer) -- chat is a right, MMO play is a
        // privilege. Placed adjacent so an admin manages all bans in one place,
        // but clearly distinct.
        super::game_admin::draw_section(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── The server's books (2026-12-22): costs, income and their history; the owner's to write ──
        books::draw(ui, theme, state, role);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Every admin action and the admin log (2026-10-22): the server's own registry ──
        all_actions::draw(ui, theme, state);

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // ── Admin map (v0.933): the full action surface, data-driven ──
        draw_admin_map(ui, theme);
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

/// Channels spreadsheet (admin only, lives inside the ADMIN tinted section). One row per channel
/// with editable cells: Name | Who can read | Who can post | Voice | Federated | Longest line |
/// Delete | Up | Down, under a titles' row that ends in the table's one Save (2026-12-19), and its
/// description on a line under it, then the text pinned at the room's top. Plus a "+ new channel"
/// row at the bottom. Every cell is its
/// column's width and CHANNEL_ROW_H tall ([`row_cell`]), so every column lines up under its title.
pub(crate) fn draw_channels_admin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.channels_title"));
    widgets::glossary_note(ui, theme, "server_settings.page.channels_intro");
    ui.add_space(theme.spacing_xs);
    widgets::body_hint(ui, theme, t("chat.level_read_hint"));
    ui.add_space(theme.spacing_xs);
    widgets::body_hint(ui, theme, t("chat.level_post_hint"));
    ui.add_space(theme.spacing_xs);
    widgets::body_hint(ui, theme, t("server_settings.page.voice_note"));
    ui.add_space(theme.spacing_xs);
    widgets::glossary_note(ui, theme, "server_settings.page.federated_note");
    // Say what "Federated" actually bridges to RIGHT NOW (federation-ux.md
    // build order 5): a live peer list beats an abstract checkbox.
    // The peers come from the Federation section's view (the server's federation.list, which
    // that section loads); until it has loaded, say where they are.
    {
        let view = state.servers.admin_console.federation.as_ref();
        let peers: Vec<String> = view
            .and_then(|v| v["peers"].as_array())
            .map(|ps| ps.iter().filter(|p| p["federates"] == true).filter_map(|p| p["name"].as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        let line = if view.is_none() {
            t("server_settings.page.peers_unloaded").to_string()
        } else if peers.is_empty() {
            t("server_settings.page.peers_none").to_string()
        } else {
            tf("server_settings.page.peers_list", &[("peers", &peers.join(t("common.list_separator")))])
        };
        ui.add_space(theme.spacing_xs);
        widgets::body_hint(ui, theme, &line);
    }
    ui.add_space(theme.spacing_sm);

    // One set of column widths for the titles and every row ([`channel_columns`], 2026-12-19), so
    // each column lines up under its title whatever a row holds.
    let cols = channel_columns(ui, theme);
    let channels = state.chat.chat_channels.clone();
    // The titles' one Save is live while any row differs from its channel. A row has a draft only
    // while it differs (below), so an untouched row always shows what the server last sent, and
    // Save never sends a row nobody changed.
    let any_changed = channels.iter().any(|ch| {
        state.servers.server_settings_channel_drafts.get(&ch.id).is_some_and(|d| !channel_changes(ch, d).is_empty())
    });
    let save_clicked = channel_grid_header(ui, theme, &cols, any_changed);
    // What the last Save did, a line per row it touched (saved, or not saved and why), under the
    // Save that did it.
    for line in &state.servers.server_settings_channel_lines {
        let color = if line.kind == widgets::AlertKind::Error { theme.danger() } else { theme.success() };
        ui.add(egui::Label::new(RichText::new(&line.text).size(theme.font_size_small).color(color)).wrap());
    }

    use humanity_protocol::keep_time::kept;
    let server_keeps = state.servers.server_settings.as_ref().map_or(humanity_protocol::keep_time::YEAR, |s| s.message_keep_minutes);
    let mut delete_id: Option<String> = None;
    // (name, target_position) for /channel-reorder — the up/down buttons
    // send the row's display index ± 1 as the absolute position. (v0.722)
    let mut reorder: Option<(String, i32)> = None;

    for (ci, ch) in channels.iter().enumerate() {
        // The row's edit: its draft if it has one, else the channel as the server sent it.
        let mut draft = state.servers.server_settings_channel_drafts.get(&ch.id).cloned().unwrap_or_else(|| channel_draft(ch));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = CHANNEL_GAP;
            // Every cell is exactly its column's width ([`row_cell`]), so the next starts at
            // the same place in every row and in the titles' row.
            // Emoji in a channel's name or blurb draw as the pack's pictures
            // (docs/design/emoji.md rung 5); show_sized is add_sized for such a box.
            row_cell(ui, cols[0], |ui| {
                widgets::emoji::text_box::show_sized(
                    egui::TextEdit::singleline(&mut draft.name).layouter(&mut widgets::emoji::text_box::one_line),
                    ui,
                    Vec2::new(cols[0], CHANNEL_ROW_H),
                ).response.response.hint("server_settings.page.channel_name_box_hint");
            });
            // Who can read and who can post (chat/access.rs, the same pickers as the channel's
            // editor), each exactly its column's width: as wide as its longest choice.
            row_cell(ui, cols[1], |ui| crate::gui::pages::chat::access::read_picker(ui, &ch.id, cols[1], &mut draft.read_level));
            row_cell(ui, cols[2], |ui| crate::gui::pages::chat::access::post_picker(ui, &ch.id, cols[2], &mut draft.post_level));
            row_cell(ui, cols[3], |ui| {
                with_hint(ui, "server_settings.page.channel_voice_box_hint", |ui| centered_checkbox(ui, theme, &mut draft.voice_enabled))
            });
            if ch.local_only {
                // Guaranteed local-only room: the Federated toggle is locked
                // OFF. The relay refuses it anyway (v0.1132); this makes the
                // guarantee visible instead of a silently ignored click.
                row_cell(ui, cols[4], |ui| {
                    ui.add_sized(
                        Vec2::new(cols[4], CHANNEL_ROW_H),
                        egui::Label::new(
                            RichText::new(t("server_settings.page.channel_local"))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        ),
                    )
                    .hint("server_settings.page.channel_local_hint");
                });
                draft.federated = false;
            } else {
                row_cell(ui, cols[4], |ui| {
                    with_hint(ui, "server_settings.page.channel_federated_box_hint", |ui| centered_checkbox(ui, theme, &mut draft.federated))
                });
            }
            // The room's own longest line (GitHub #85, 2026-12-21): 0 leaves each poster's role
            // limit; above it, it replaces the role's there, up to the admins' own ceiling.
            row_cell(ui, cols[5], |ui| {
                let ceiling = humanity_protocol::chat_access::CHANNEL_LINE_CEILING as u32;
                ui.add_sized(
                    Vec2::new(cols[5], CHANNEL_ROW_H),
                    egui::DragValue::new(&mut draft.max_chars)
                        .range(0..=ceiling)
                        .speed(10.0)
                        .custom_formatter(|n, _| if n <= 0.0 { t("server_settings.page.channel_max_chars_role").to_string() } else { format!("{n:.0}") }),
                )
                .hint("server_settings.page.channel_max_chars_box_hint");
            });
            let small = |b: widgets::Button<'static>| b.size(widgets::ButtonSize::Small).min_height(CHANNEL_ROW_H);
            if row_cell(ui, cols[6], |ui| {
                small(widgets::Button::danger(t("common.delete")).hint("server_settings.page.channel_delete_hint")).show(ui, theme)
            }) {
                delete_id = Some(ch.id.clone());
            }
            // Reorder (v0.722 commands-to-buttons pass — /channel-reorder had
            // no GUI). Up/down sends the row's index ± 1 as the new position. The first row's Up
            // and the last row's Down are empty cells, so the columns still line up.
            if row_cell(ui, cols[7], |ui| {
                ci > 0 && small(widgets::Button::ghost(t("server_settings.page.channel_up")).hint("server_settings.page.channel_up_hint")).show(ui, theme)
            }) {
                reorder = Some((ch.name.clone(), ci as i32 - 1));
            }
            if row_cell(ui, cols[8], |ui| {
                ci + 1 < channels.len()
                    && small(widgets::Button::ghost(t("server_settings.page.channel_down")).hint("server_settings.page.channel_down_hint")).show(ui, theme)
            }) {
                reorder = Some((ch.name.clone(), ci as i32 + 1));
            }
        });
        // Its description, as wide as the row above it (never past a narrow window's edge).
        let table = cols.iter().sum::<f32>() + CHANNEL_GAP * (CHANNEL_COLS - 1) as f32;
        let wide = table.min(ui.available_width());
        widgets::emoji::text_box::show_sized(
            egui::TextEdit::singleline(&mut draft.description).hint_text(t("server_settings.page.col_description"))
                .layouter(&mut widgets::emoji::text_box::one_line),
            ui,
            Vec2::new(wide, CHANNEL_ROW_H),
        ).response.response.hint("server_settings.page.col_description_hint");
        // The text pinned at the room's top (2026-12-24, chat/pinned_text.rs): as many lines as it
        // takes, one while it is empty.
        ui.add_space(theme.spacing_xs);
        widgets::emoji::text_box::show(
            egui::TextEdit::multiline(&mut draft.pinned_text)
                .hint_text(t("server_settings.page.pinned_text"))
                .desired_rows(1)
                .desired_width(wide)
                .char_limit(humanity_protocol::chat_access::PINNED_TEXT_CEILING)
                .layouter(&mut widgets::emoji::text_box::lines),
            ui,
        ).response.response.hint("server_settings.page.pinned_text_hint");
        // How long the room keeps its messages (2026-12-24, widgets/keep_time.rs): its own time, or
        // the server's, which the picker names; and what a shorter time deletes, before Save.
        ui.add_space(theme.spacing_xs);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("keep_time.label")).size(theme.font_size_small).color(theme.text_secondary()));
            widgets::keep_time::picker(ui, &ch.id, "keep_time.room_hint", &mut draft.keep_minutes, Some(server_keeps));
            // The heading it stands under in the list of rooms (chat/headings.rs).
            ui.add_space(theme.spacing_md);
            ui.label(RichText::new(t("server_settings.page.heading")).size(theme.font_size_small).color(theme.text_secondary()));
            widgets::emoji::text_box::show(
                egui::TextEdit::singleline(&mut draft.heading)
                    .desired_width(CHANNEL_HEADING_W)
                    .char_limit(humanity_protocol::chat_access::HEADING_CEILING)
                    .layouter(&mut widgets::emoji::text_box::one_line),
                ui,
            ).response.response.hint("server_settings.page.heading_hint");
        });
        let (now, then) = (kept(ch.keep_minutes, server_keeps), kept(draft.keep_minutes, server_keeps));
        if widgets::keep_time::shortens(now, then) {
            let words = tf("keep_time.shorter_room", &[("name", &ch.name), ("time", &widgets::keep_time::words(then))]);
            ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.warning())).wrap());
        }
        ui.add_space(theme.spacing_sm);
        // Keep a draft only while the row differs from its channel.
        if channel_changes(ch, &draft).is_empty() {
            state.servers.server_settings_channel_drafts.remove(&ch.id);
        } else {
            state.servers.server_settings_channel_drafts.insert(ch.id.clone(), draft);
        }
    }
    if let Some((name, pos)) = reorder {
        let cmd = format!("/channel-reorder {} {}", name, pos);
        send_slash(state, &cmd);
        state.servers.server_settings_status = StatusLine::done(sent_line(&cmd));
    }
    if save_clicked {
        save_channel_rows(state, &channels);
    }

    ui.add_space(theme.spacing_sm);
    ui.separator();
    ui.add_space(theme.spacing_sm);

    // "+ new channel" sticky row at bottom.
    widgets::subsection_label(ui, theme, t("server_settings.page.new_channel_title"));
    ui.add_space(theme.spacing_xs);
    let new_draft = &mut state.servers.server_settings_new_channel;
    let mut create_clicked = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = CHANNEL_GAP;
        widgets::emoji::text_box::show_sized(
            egui::TextEdit::singleline(&mut new_draft.name).hint_text(t("server_settings.page.new_channel_name_placeholder"))
                .layouter(&mut widgets::emoji::text_box::one_line),
            ui,
            Vec2::new(cols[0], CHANNEL_ROW_H),
        ).response.response.hint("server_settings.page.new_channel_name_hint");
        widgets::emoji::text_box::show_sized(
            egui::TextEdit::singleline(&mut new_draft.description).hint_text(t("server_settings.page.new_channel_description_placeholder"))
                .layouter(&mut widgets::emoji::text_box::one_line),
            ui,
            Vec2::new(CHANNEL_DESCRIPTION_W, CHANNEL_ROW_H),
        ).response.response.hint("server_settings.page.new_channel_description_hint");
        let valid = !new_draft.name.trim().is_empty();
        if widgets::Button::primary(t("server_settings.page.create"))
            .size(widgets::ButtonSize::Small)
            .min_height(CHANNEL_ROW_H)
            .disabled(!valid)
            .hint("chat.levels_new_channel")
            .show(ui, theme)
        {
            create_clicked = true;
        }
    });

    // Step F's recovery-phrase guard: a channel name or description holding it is not sent.
    let create_clicked = create_clicked && {
        let draft = &state.servers.server_settings_new_channel;
        let held = crate::engine::warnings::holds_own_phrase(state, &[&draft.name, &draft.description]);
        if held {
            state.servers.server_settings_status = StatusLine::problem(crate::net::warnings::guard_line());
        }
        !held
    };
    if create_clicked {
        let name = state.servers.server_settings_new_channel.name.trim().to_string();
        let desc = state.servers.server_settings_new_channel.description.trim().to_string();
        // The relay's /channel-create (it never handled a `channel_create` message, so this
        // button made nothing until 2026-11-02). It reads and posts at Members to begin with.
        let cmd = if desc.is_empty() { format!("/channel-create {name}") } else { format!("/channel-create {name} {desc}") };
        send_slash(state, &cmd);
        state.servers.server_settings_new_channel = crate::gui::ChannelDraft::default();
        state.servers.server_settings_status = StatusLine::done(tf("server_settings.page.status_channel_create", &[("name", &name)]));
    }

    if let Some(id) = delete_id {
        // The relay's /channel-delete (it never handled a `channel_delete` message either).
        send_slash(state, &format!("/channel-delete {id}"));
        state.servers.server_settings_status = StatusLine::done(tf("server_settings.page.status_channel_delete", &[("id", &id)]));
        state.servers.server_settings_channel_drafts.remove(&id);
    }
}

/// A row's edit as its channel stands: what a row shows until someone changes it.
fn channel_draft(ch: &crate::gui::ChatChannel) -> crate::gui::ChannelDraft {
    crate::gui::ChannelDraft {
        name: ch.name.clone(),
        description: ch.description.clone(),
        read_level: ch.read_level,
        post_level: ch.post_level,
        federated: ch.federated,
        voice_enabled: ch.voice_enabled,
        max_chars: ch.max_chars,
        pinned_text: ch.pinned_text.clone(),
        keep_minutes: ch.keep_minutes,
        heading: ch.heading.clone(),
    }
}

/// The columns a row's edit changes from its channel, by their titles (empty: nothing changed).
/// The name, description and pinned text count as the relay keeps them, trimmed; who can post counts as it will
/// be kept, never wider than who can read (`normalized_post`); Federated does not count on a
/// local-only room, which is never federated.
fn channel_changes(ch: &crate::gui::ChatChannel, d: &crate::gui::ChannelDraft) -> Vec<&'static str> {
    let mut out = Vec::new();
    if d.name.trim() != ch.name {
        out.push(t("server_settings.page.col_name"));
    }
    if d.description.trim() != ch.description {
        out.push(t("server_settings.page.col_description"));
    }
    if d.read_level != ch.read_level {
        out.push(t("chat.level_read_label"));
    }
    if humanity_protocol::chat_access::normalized_post(d.read_level, d.post_level) != ch.post_level {
        out.push(t("chat.level_post_label"));
    }
    if d.voice_enabled != ch.voice_enabled {
        out.push(t("server_settings.page.col_voice"));
    }
    if !ch.local_only && d.federated != ch.federated {
        out.push(t("server_settings.page.col_federated"));
    }
    if d.max_chars != ch.max_chars {
        out.push(t("server_settings.page.col_max_chars"));
    }
    if d.pinned_text.trim() != ch.pinned_text {
        out.push(t("server_settings.page.pinned_text"));
    }
    if d.keep_minutes != ch.keep_minutes {
        out.push(t("keep_time.label"));
    }
    if d.heading.trim() != ch.heading {
        out.push(t("server_settings.page.heading"));
    }
    out
}

/// The titles' one Save (2026-12-19): every row with a change is saved, or says why not. A row
/// with a name, no recovery phrase in its words (Step F's guard) and a connection to send on is
/// applied here, so the chat shows it at once, and sent as `channel_update` (the relay keeps it
/// and sends every connected app the new channel list); its draft goes, so the row shows the
/// channel again. Any other row keeps its draft, so nothing typed is lost. Each row touched gets a
/// line: "#lounge: saved (Name, Who can post)." or "#news: not saved. A channel needs a name."
fn save_channel_rows(state: &mut GuiState, channels: &[crate::gui::ChatChannel]) {
    let connected = state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected());
    let mut lines = Vec::new();
    for ch in channels {
        let Some(draft) = state.servers.server_settings_channel_drafts.get(&ch.id).cloned() else { continue };
        let changed = channel_changes(ch, &draft);
        if changed.is_empty() {
            continue;
        }
        let name = draft.name.trim().to_string();
        let why = if name.is_empty() {
            Some(t("server_settings.page.channels_not_saved_no_name"))
        } else if crate::engine::warnings::guard_stops(state, &[&draft.name, &draft.description, &draft.pinned_text]) {
            Some(t("server_settings.page.channels_not_saved_phrase"))
        } else if !connected {
            Some(t("server_settings.page.channels_not_saved_offline"))
        } else {
            None
        };
        if let Some(why) = why {
            lines.push(StatusLine::problem(tf("server_settings.page.channels_not_saved_row", &[("name", &ch.name), ("why", &why)])));
            continue;
        }
        let post = humanity_protocol::chat_access::normalized_post(draft.read_level, draft.post_level);
        if let Some(c) = state.chat.chat_channels.iter_mut().find(|c| c.id == ch.id) {
            c.name = name.clone();
            c.description = draft.description.trim().to_string();
            c.read_level = draft.read_level;
            c.post_level = post;
            c.voice_enabled = draft.voice_enabled;
            c.federated = draft.federated && !c.local_only;
            c.max_chars = draft.max_chars;
            c.pinned_text = draft.pinned_text.trim().to_string();
            c.keep_minutes = draft.keep_minutes;
            c.heading = draft.heading.trim().to_string();
        }
        if let Some(ref client) = state.chat.ws_client {
            let msg = serde_json::json!({
                "type": "channel_update",
                "channel_id": ch.id,
                "name": name,
                "description": draft.description.trim(),
                "read_level": draft.read_level.as_str(),
                "post_level": post.as_str(),
                "voice_enabled": draft.voice_enabled,
                "federated": draft.federated && !ch.local_only,
                "max_chars": draft.max_chars,
                "pinned_text": draft.pinned_text.trim(),
                "keep_minutes": draft.keep_minutes.unwrap_or(humanity_protocol::keep_time::AS_SERVER),
                "heading": draft.heading.trim(),
            });
            client.send(&msg.to_string());
        }
        state.servers.server_settings_channel_drafts.remove(&ch.id);
        lines.push(StatusLine::done(tf("server_settings.page.channels_saved_row", &[("name", &name), ("what", &changed.join(t("common.list_separator")))])));
    }
    state.servers.server_settings_channel_lines = lines;
}

/// Server-wide policy editor (admin only, lives inside the ADMIN tinted
/// section). Per-role chat character limits + image/file/voice/streaming
/// toggles + max upload + allowed extensions. v0.200.0.
///
/// Editing pattern: the displayed values come from
/// `state.server_settings_draft` if set, otherwise from
/// `state.server_settings` (the cached relay-broadcast state). Click
/// "Edit" to copy the cache into the draft. "Save" sends a
/// `server_settings_update` WS message; the relay broadcasts the new
/// state which clears the draft on next receive. "Cancel" drops the draft.
fn draw_server_policy_admin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.policy_title"));
    // The intro no longer names "the post-quantum-signature requirement": that toggle was
    // removed with the full-PQ cutover (see "Security policy" below), so it named a setting
    // this section does not have.
    widgets::body_hint(ui, theme, t("server_settings.page.policy_intro"));
    ui.add_space(theme.spacing_sm);

    // Always-editable (operator 2026-05-15: "make it so the policy
    // settings are individually editable without clicking the edit
    // policy button. Seems like unnecessary friction."). The draft is
    // the live working copy; it's seeded from the cached relay-broadcast
    // state and only pushed to the relay when the operator clicks Save
    // Changes (server-wide settings must NOT broadcast on every keystroke).
    // The draft is made from the server's REAL settings only, never from defaults: until they
    // arrive there is no form and nothing to save (gui/connections.rs `page_draft`; review of
    // BUG-135 option 2, second round, finding 3: Save wrote every default back). When new
    // settings arrive, a draft with no unsaved edits follows them, and one with edits is kept
    // (`draft_after_settings_arrive`). Two admins editing at once: "Revert to server state"
    // is the escape hatch.
    let Some(cached) = state.servers.server_settings.clone() else {
        widgets::body_hint(ui, theme, t("server_settings.page.policy_waiting"));
        return;
    };
    state.servers.server_settings_draft = crate::gui::connections::page_draft(state.servers.server_settings_draft.as_ref(), Some(&cached));
    let effective = state.servers.server_settings_draft.clone().unwrap_or_else(|| cached.clone());

    // Last-updated badge (informational).
    if let Some(ref s) = state.servers.server_settings {
        let updated_text = if s.updated_at == 0 {
            t("server_settings.page.policy_never_modified").to_string()
        } else {
            let by = if s.updated_by.is_empty() { "?".to_string() }
                     else if s.updated_by.len() > 16 { format!("{}…{}", humanity_core::text::prefix(&s.updated_by, 6), humanity_core::text::suffix(&s.updated_by, 6)) }
                     else { s.updated_by.clone() };
            let when = crate::gui::pages::chat::format_date_minute(s.updated_at.max(0) as u64);
            tf("server_settings.page.policy_last_updated", &[("when", &when), ("who", &by)])
        };
        widgets::body_hint(ui, theme, &updated_text);
        ui.add_space(theme.spacing_sm);
    }

    {
        // ── ALWAYS-EDITABLE ──
        // No mode toggle. Borrow-checker pattern: clone the draft into a
        // local, build the UI against it, write back at the end; Save
        // sends the WS update, Revert resets the draft from cache.
        let _ = effective; // draft is now the single source for the inputs
        let mut draft = state.servers.server_settings_draft.clone().unwrap_or_else(|| cached.clone());
        // The world clock's speed has its own control and Apply (Shared world
        // clock, world_clock_admin.rs), and this Save does not send it: follow
        // the server's, so a clock change never reads as an unsaved edit here.
        draft.world_time_scale = cached.world_time_scale;
        // Likewise the fleet's supply (Fleet supply, fleet_ledger.rs).
        draft.fleet_supply_mode = cached.fleet_supply_mode.clone();
        draft.gameplay_rules = cached.gameplay_rules.clone(); // and the gameplay rules (gameplay_rules_admin.rs)
        // v0.262.4: the obsolete "Per-role limits" header + the dead
        // pointer hint were trimmed (operator: "trimmed of obsolete
        // options now"). Per-role chars/upload-MB/uploads-kept moved to
        // the Roles table in R4; the legacy server_settings.max_*_<tier>
        // columns remain only as inert back-compat shadows. What's left
        // here is genuinely server-wide.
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
        ui.add_space(theme.spacing_md);

        // Each number box takes its hint from `with_hint` (int_input applies the waiting hint).
        widgets::form_row(ui, theme, t("server_settings.page.disk_cap_label"), |ui| {
            with_hint(ui, "server_settings.page.disk_cap_hint", |ui| int_input(ui, &mut draft.max_total_upload_mb, 1, 1_000_000));
        });

        ui.add_space(theme.spacing_md);
        widgets::subsection_label(ui, theme, t("server_settings.page.dm_retention_title"));
        widgets::glossary_note(ui, theme, "server_settings.page.dm_retention_intro");
        widgets::form_row(ui, theme, t("server_settings.page.dm_retention_label"), |ui| {
            with_hint(ui, "server_settings.page.dm_retention_hint", |ui| int_input(ui, &mut draft.dm_mailbox_ttl_days, 1, 365));
        });

        // The organisation door (rung 0, 2026-12-09, relay/handlers/door.rs): how long notes that
        // came in through an organisation pass wait, and each sender's daily allowance of them.
        ui.add_space(theme.spacing_md);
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

        ui.add_space(theme.spacing_md);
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

        // Erased accounts remembered (BUG-135, the operator's option 2, 2026-10-04): the
        // relay's storage/erased_accounts.rs, culled by these two numbers.
        ui.add_space(theme.spacing_md);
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

        ui.add_space(theme.spacing_sm);
        widgets::subsection_label(ui, theme, t("server_settings.page.security_title"));
        // Full-PQ: the "Require post-quantum signatures" toggle was removed.
        // It only existed to gate the Ed25519→Dilithium migration. The
        // identity now IS Dilithium3 for every client, the relay always
        // verifies the Dilithium `pq_signature`, and there is no Ed25519
        // chat path to fall back to — so a per-server enforcement switch
        // is meaningless. (The struct field is left inert; nothing reads
        // it. Master sharing/voice/streaming live in the Roles grid's
        // "Server master" row.)
        widgets::form_row(ui, theme, t("server_settings.page.extensions_label"), |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut draft.allowed_file_extensions)
                    .desired_width(280.0)
                    .hint_text("png,jpg,pdf,…"), // i18n-exempt: file extensions, the same in every language
            ).hint("server_settings.page.extensions_hint");
        });

        ui.add_space(theme.spacing_sm);
        // Dirty = the working draft differs from the cached relay state.
        // Save is only enabled when dirty (server-wide settings must not
        // re-broadcast a no-op to every client).
        let dirty = draft != cached;
        if dirty {
            widgets::body_hint(ui, theme, t("server_settings.page.unsaved"));
        } else {
            widgets::body_hint(ui, theme, t("server_settings.page.no_unsaved"));
        }
        draw_changed_underneath_note(ui, theme, state, dirty);
        ui.add_space(theme.spacing_xs);
        let mut save_clicked = false;
        let mut cancel_clicked = false;
        ui.horizontal(|ui| {
            ui.add_enabled_ui(dirty, |ui| {
                save_clicked = widgets::Button::primary(t("server_settings.page.save_changes"))
                    .hint("server_settings.page.save_changes_hint")
                    .show(ui, theme);
            });
            ui.add_space(theme.spacing_sm);
            ui.add_enabled_ui(dirty, |ui| {
                cancel_clicked = widgets::Button::secondary(t("server_settings.page.revert"))
                    .hint("server_settings.page.revert_hint")
                    .show(ui, theme);
            });
        });

        // Persist the (possibly-edited) draft back to state. Without this
        // every frame would overwrite the user's typing with the prior frame's
        // value because the local `draft` is dropped at end of this block.
        state.servers.server_settings_draft = Some(draft.clone());

        if save_clicked {
            // Same payload builder the Roles-grid "Server master" row uses
            // (the 4 master sharing/voice/streaming switches live there
            // now). ONE builder so the two entry points can never drift.
            send_server_settings_update(state, &draft);
            state.discard_server_settings_draft();
            let now = ui.ctx().input(|i| i.time);
            state.toast(t("server_settings.page.toast_policy_sent"), crate::gui::ToastKind::Success, now);
        }
        if cancel_clicked {
            state.discard_server_settings_draft();
        }
    }
}

/// What the page says above a section's Save button while its working copy holds unsaved edits
/// and the server's settings changed under them (another admin saved, or they changed while this
/// app was offline; gui/connections.rs `changed_under_edits`): `server_settings.page.changed_underneath`.
/// One line, because Save sends the whole copy. The Files page's Admin tab draws it too.
pub(crate) fn draw_changed_underneath_note(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, dirty: bool) {
    if dirty && state.servers.server_settings_changed_underneath {
        ui.label(RichText::new(t("server_settings.page.changed_underneath")).size(theme.font_size_small).color(theme.warning()));
    }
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
    // Set when the "Server master" row's Save is clicked — applied after
    // the grid closure (same deferred pattern as pending_save/_delete so
    // we don't send mid-borrow). Carries the full edited ServerSettings.
    let mut pending_master_save: Option<crate::relay::storage::ServerSettings> = None;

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
            // relationship is visually self-evident. Edits mutate the
            // shared `state.server_settings_draft` (draw_server_policy_admin
            // seeded it earlier this frame); the row's own Save sends the
            // same `server_settings_update` payload the Server-policy Save
            // uses. `Upload` has no server-wide master (legacy general
            // can_upload is per-role only) so that cell is a dash, and
            // so is `Edit ship` (ship homes increment 5: per-role only).
            // Until the server's settings arrive the row shows dashes and no Save (gui/
            // connections.rs `page_draft`): toggles edited over defaults would save them.
            // A dash is "-": the v0.364 em-dash sweep had turned the old one into ", ",
            // which drew a stray comma in every empty cell.
            let known = state.servers.server_settings.clone().zip(crate::gui::connections::page_draft(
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
                let ss_dirty = ss_draft != ss_cached;
                ui.add_enabled_ui(ss_dirty, |ui| {
                    if widgets::Button::primary(t("common.save")).hint("server_settings.page.master_save_hint").show(ui, theme) {
                        pending_master_save = Some(ss_draft.clone());
                    }
                });
                // Col 13 — cannot delete the master.
                dash(ui);
                ui.end_row();
                // Persist edits so next frame — and the Server-policy
                // "Save Changes" button — see them (shared draft).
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
                    ui.painter().rect_filled(sw, 3.0, parse_role_color_ss(&draft.color, theme));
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
    if let Some(ss) = pending_master_save {
        // Same payload + behavior as the Server-policy "Save Changes"
        // button (clear the draft so it re-seeds from the relay's echo).
        send_server_settings_update(state, &ss);
        state.discard_server_settings_draft();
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
/// reclaims resources without SSHing the VPS. Soft toggles edit the
/// SAME shared `server_settings_draft` + `send_server_settings_update`
/// helper the Server-policy / Server-master row use (one builder, can't
/// drift). Daemon control goes through the tightly-allowlisted relay
/// bridge (`crate::relay::services`) via `service_control`.
fn draw_services_admin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::subsection_label(ui, theme, t("server_settings.page.services_title"));
    widgets::glossary_note(ui, theme, "server_settings.page.services_intro");
    ui.add_space(theme.spacing_sm);

    // Shared draft — identical source the Server-policy Save + the
    // Server-master row use, so soft toggles never drift.
    // Made from the server's real settings only (gui/connections.rs `page_draft`): until they
    // arrive the soft gates show dashes and cannot be saved, while the daemon controls,
    // which do not use them, work as usual.
    let cached = state.servers.server_settings.clone();
    let mut draft = crate::gui::connections::page_draft(state.servers.server_settings_draft.as_ref(), cached.as_ref());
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

    // Persist the (possibly-edited) draft back to state so the soft
    // checkbox isn't reverted next frame.
    if draft.is_some() {
        state.servers.server_settings_draft = draft.clone();
    }

    ui.add_space(theme.spacing_sm);
    let dirty = draft.is_some() && draft != cached;
    draw_changed_underneath_note(ui, theme, state, dirty);
    ui.horizontal(|ui| {
        ui.add_enabled_ui(dirty, |ui| {
            if widgets::Button::primary(t("server_settings.page.save_toggles"))
                .hint("server_settings.page.save_toggles_hint")
                .show(ui, theme)
            {
                if let Some(ref draft) = draft {
                    send_server_settings_update(state, draft);
                }
                state.discard_server_settings_draft();
                let now = ui.ctx().input(|i| i.time);
                state.toast(t("server_settings.page.toast_toggles_sent"), crate::gui::ToastKind::Success, now);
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

/// Build & send the full `server_settings_update` WS payload from a draft.
///
/// Called from TWO entry points that edit the SAME `ServerSettings`
/// object: the Server-policy "Save Changes" button (disk cap / PQ gate /
/// extensions) and the Roles-grid "Server master" row's Save (the 4
/// master sharing/voice/streaming kill-switches). One builder so the
/// payloads can never silently drift apart. Sets `server_settings_status`, a problem when not connected
/// (different `state` field than `ws_client`, so the disjoint borrow is
/// fine — same pattern the call sites used inline before extraction).
pub(crate) fn send_server_settings_update(
    state: &mut GuiState,
    draft: &crate::relay::storage::ServerSettings,
) {
    if let Some(ref client) = state.chat.ws_client {
        if client.is_connected() {
            client.send(&settings_update_frame(draft).to_string());
            state.servers.server_settings_status = StatusLine::done(t("server_settings.page.status_policy_sent"));
        } else {
            state.servers.server_settings_status = StatusLine::problem(t("server_settings.page.status_not_connected"));
        }
    }
}

/// The `server_settings_update` frame for `draft`: every setting the Save buttons send, the
/// four of the Media page's Admin tab included (pages/files/admin.rs).
pub(crate) fn settings_update_frame(draft: &crate::relay::storage::ServerSettings) -> serde_json::Value {
    serde_json::json!({
        "type": "server_settings_update",
        "max_chars_unverified": draft.max_chars_unverified,
        "max_chars_verified":   draft.max_chars_verified,
        "max_chars_mod":        draft.max_chars_mod,
        "max_chars_admin":      draft.max_chars_admin,
        "image_sharing_enabled": draft.image_sharing_enabled,
        "file_sharing_enabled":  draft.file_sharing_enabled,
        // v0.201: per-role upload caps. Legacy single
        // max_upload_mb omitted — server's v0.201 handler
        // applies the per-role values directly.
        "max_upload_mb_unverified": draft.max_upload_mb_unverified,
        "max_upload_mb_verified":   draft.max_upload_mb_verified,
        "max_upload_mb_mod":        draft.max_upload_mb_mod,
        "max_upload_mb_admin":      draft.max_upload_mb_admin,
        "voice_channels_enabled":  draft.voice_channels_enabled,
        "video_streaming_enabled": draft.video_streaming_enabled,
        "allowed_file_extensions": draft.allowed_file_extensions,
        // v0.237 server-wide disk cap + v0.238 per-role FIFO.
        "max_total_upload_mb":     draft.max_total_upload_mb,
        "max_uploads_per_user_unverified": draft.max_uploads_per_user_unverified,
        "max_uploads_per_user_verified":   draft.max_uploads_per_user_verified,
        "max_uploads_per_user_mod":        draft.max_uploads_per_user_mod,
        "max_uploads_per_user_admin":      draft.max_uploads_per_user_admin,
        // PQ Increment 3: gated hard-enforcement toggle.
        "require_pq_signatures":           draft.require_pq_signatures,
        // Server→Services (v0.262.16): P2P-distribution soft gate.
        "p2p_distribution_enabled":        draft.p2p_distribution_enabled,
        // Server description shown in the launcher (v0.478.1).
        "server_description":              draft.server_description,
        // Server display name (v0.480).
        "server_name":                    draft.server_name,
        // Sealed-sender DM mailbox TTL (2026-08-23).
        "dm_mailbox_ttl_days":            draft.dm_mailbox_ttl_days,
        // The organisation door (2026-12-09).
        "org_mail_ttl_days":              draft.org_mail_ttl_days,
        "door_day_mib":                   draft.door_day_mib,
        // Public message retention (2026-08-24).
        "message_keep_minutes":           draft.message_keep_minutes,
        // Erased accounts remembered: days and cap (BUG-135, 2026-10-04).
        "erased_accounts_ttl_days":       draft.erased_accounts_ttl_days,
        "erased_accounts_cap":            draft.erased_accounts_cap,
        // Guaranteed local-only room toggle (v0.1132).
        "local_channel_enabled":           draft.local_channel_enabled,
        // The Media page (2026-10-11): who sees it, its space and each person's share
        // (pages/files/admin.rs).
        "media_visibility":                draft.media_visibility,
        "media_budget_mb":                 draft.media_budget_mb,
        "media_per_person_mb":             draft.media_per_person_mb,
    })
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

/// Local hex→Color32 for the roles editor swatch (server_settings.rs has
/// no access to chat.rs::parse_role_color). #RRGGBB, theme fallback.
fn parse_role_color_ss(hex: &str, theme: &Theme) -> Color32 {
    let h = hex.trim().trim_start_matches('#');
    // Six hex digits, read whole: the colour comes from the server, and cutting other text two
    // bytes at a time could fall inside a character and panic (BUG-340).
    if h.len() == 6 && h.bytes().all(|c| c.is_ascii_hexdigit()) {
        let [_, r, g, b] = u32::from_str_radix(h, 16).unwrap_or(0).to_be_bytes();
        return Color32::from_rgb(r, g, b); // theme-exempt: data-driven role color
    }
    theme.text_muted()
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


/// One cell of a Server Settings table row (the Channels table's, and the Members table's erase
/// action, admin_erase.rs): exactly `width` wide and [`CHANNEL_ROW_H`] tall whatever it holds,
/// laid out left to right and centred up and down, so the next cell starts at the same place in
/// every row and in the titles' row (2026-12-19). egui's `add_sized` and
/// `allocate_ui_with_layout` both grow a cell to fit what is in it, which is how the wider "Who can
/// post" picker of #announcements once pushed the rest of its row right of every other row's.
fn row_cell<R>(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let (_, rect) = ui.allocate_space(Vec2::new(width, CHANNEL_ROW_H));
    let mut cell = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(Layout::left_to_right(Align::Center)));
    add(&mut cell)
}

/// The Channels table's column widths, worked out each frame from the words this language gives
/// them, and shared by the titles and every row (the operator, 2026-12-19: "Also you see the column
/// displacement from admins and moderators? We should fix that."). A picker's column is as wide as
/// its longest choice (egui's ComboBox treats the width it is given as a least width and grows to
/// fit its words, so a narrower column let "Moderators and admins" push its row out of line), a
/// button's as wide as its words, and every column at least as wide as its title.
fn channel_columns(ui: &egui::Ui, theme: &Theme) -> [f32; CHANNEL_COLS] {
    use crate::gui::pages::chat::access::{post_word, read_word};
    use humanity_protocol::chat_access::{PostLevel, ReadLevel};
    let sp = ui.spacing();
    let button_font = egui::TextStyle::Button.resolve(ui.style());
    let small = egui::FontId::proportional(theme.font_size_small);
    let wide = |words: &str, font: &egui::FontId| ui.painter().layout_no_wrap(words.to_string(), font.clone(), Color32::PLACEHOLDER).size().x;
    // A picker: its widest choice, then its arrow after a gap, inside its frame's padding, with a
    // point each side for the frame's line.
    let picker = |widest: f32| widest + sp.icon_spacing + sp.icon_width + 2.0 * sp.button_padding.x + 2.0;
    let widest_read = ReadLevel::ALL.iter().map(|l| wide(read_word(*l), &button_font)).fold(0.0_f32, f32::max);
    let widest_post = PostLevel::ALL.iter().map(|l| wide(post_word(*l), &button_font)).fold(0.0_f32, f32::max);
    // A title: its words, after the painted icon two of them carry ([`channel_grid_header`]).
    let title = |key: &'static str, icon: bool| wide(t(key), &small) + if icon { CHANNEL_TITLE_ICON + 6.0 } else { 0.0 } + 4.0;
    // A small button: its words inside the button padding.
    let button = |key: &'static str| wide(t(key), &small) + 2.0 * sp.button_padding.x + 4.0;
    [
        CHANNEL_NAME_W,
        picker(widest_read).max(title("chat.level_read_label", false)),
        picker(widest_post).max(title("chat.level_post_label", true)),
        CHANNEL_TICK_W.max(title("server_settings.page.col_voice", false)),
        CHANNEL_TICK_W.max(title("server_settings.page.col_federated", true)).max(wide(t("server_settings.page.channel_local"), &small) + 4.0),
        // The longest line's number box: its title, or its widest value (the ceiling, or the
        // words a 0 shows), inside the box's padding.
        title("server_settings.page.col_max_chars", false)
            .max(wide(t("server_settings.page.channel_max_chars_role"), &button_font) + 2.0 * sp.button_padding.x + 4.0)
            .max(wide("10000", &button_font) + 2.0 * sp.button_padding.x + 4.0),
        button("common.delete"),
        button("server_settings.page.channel_up"),
        button("server_settings.page.channel_down"),
    ]
}

/// Centered checkbox inside a Channels table cell, with a visible border. Wraps
/// `widgets::custom_checkbox` (which has a theme-driven border); without the visible border the
/// unchecked state was invisible against the page background — bug fix 2026-05-04. Its hint is
/// the caller's `with_hint(ui, key, |ui| centered_checkbox(..))`, which `custom_checkbox` takes.
fn centered_checkbox(ui: &mut egui::Ui, theme: &Theme, value: &mut bool) {
    ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
        widgets::custom_checkbox(ui, theme, value); // hint-exempt: the caller's with_hint reaches it
    });
}

/// The Channels table's titles' row, each title in its column's cell with a hover hint (operator
/// 2026-05-08: "we should provide more information about what each option does"), and at its end,
/// over the rows' Delete, Up and Down, the table's one Save (2026-12-19, the operator: "Can we
/// change this channel section to a single save button. We can put the save button at the end of
/// the row with the column titles."), greyed while no row has changed. True when Save is pressed.
fn channel_grid_header(ui: &mut egui::Ui, theme: &Theme, cols: &[f32; CHANNEL_COLS], any_changed: bool) -> bool {
    let cells: [(&str, &'static str); 6] = [
        (t("server_settings.page.col_name"),        "server_settings.page.col_name_hint"),
        (t("chat.level_read_label"),                "chat.level_read_hint"),
        (t("chat.level_post_label"),                "chat.level_post_hint"),
        (t("server_settings.page.col_voice"),       "server_settings.page.col_voice_hint"),
        (t("server_settings.page.col_federated"),   "server_settings.page.col_federated_hint"),
        (t("server_settings.page.col_max_chars"),   "server_settings.page.col_max_chars_hint"),
    ];
    let mut save = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = CHANNEL_GAP;
        for (i, (label, tip)) in cells.iter().enumerate() {
            let w = cols[i];
            // Column 2 (who can post: the eye marks a moderators-only room in the sidebar) and
            // 4 (Federated) get a painted icon before the label so the flag is recognizable at a
            // glance (operator request 2026-05-15, eye and node-graph). Others: plain labels.
            let icon_fn: Option<fn(&egui::Painter, egui::Rect, Color32)> = match i {
                2 => Some(crate::gui::widgets::icons::paint_eye),
                4 => Some(crate::gui::widgets::icons::paint_federation),
                _ => None,
            };
            row_cell(ui, w, |ui| {
                if let Some(paint) = icon_fn {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, CHANNEL_ROW_H), egui::Sense::hover());
                    let icon_rect = egui::Rect::from_min_size(
                        egui::pos2(rect.left() + 2.0, rect.center().y - CHANNEL_TITLE_ICON / 2.0),
                        Vec2::splat(CHANNEL_TITLE_ICON),
                    );
                    paint(ui.painter(), icon_rect, theme.text_muted());
                    ui.painter().text(
                        egui::pos2(icon_rect.right() + 4.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        *label,
                        egui::FontId::proportional(theme.font_size_small),
                        theme.text_muted(),
                    );
                    resp.hint(*tip);
                } else {
                    let txt = RichText::new(*label).size(theme.font_size_small).color(theme.text_muted()).strong();
                    ui.add_sized(Vec2::new(w, CHANNEL_ROW_H), egui::Label::new(txt)).hint(*tip);
                }
            });
        }
        let span = cols[6] + cols[7] + cols[8] + 2.0 * CHANNEL_GAP;
        save = row_cell(ui, span, |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                widgets::Button::primary(t("common.save"))
                    .size(widgets::ButtonSize::Small)
                    .min_height(CHANNEL_ROW_H)
                    .disabled(!any_changed)
                    .hint("server_settings.page.channel_save_hint")
                    .show(ui, theme)
            })
            .inner
        });
    });
    save
}

// ── Members Tab ─────────────────────────────────────────────────────────────

/// Members tab — list of server / group members with role + actions.
/// Spreadsheet-style. Mute, Kick, Ban and Promote act on the Overview tab's
/// Target user (or a name's menu in Chat); the one per-row action is an
/// admin's "Erase their data" (10i, `admin_erase`).
fn draw_members_tab(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, is_mod: bool) {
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
                Vec2::new(w, CHANNEL_ROW_H),
                egui::Label::new(RichText::new(label).color(theme.text_muted()).strong().size(theme.font_size_small)),
            );
        }
    });

    ui.separator();

    let _ = is_mod;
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
                    Vec2::new(160.0, CHANNEL_ROW_H),
                    crate::gui::widgets::emoji::Label::new(RichText::new(name).color(theme.text_primary())),
                );
                ui.add_sized(
                    Vec2::new(200.0, CHANNEL_ROW_H),
                    // The part of their DID after `did:hum:`, which is what the list has them under.
                    egui::Label::new(RichText::new(&member.id).monospace().color(theme.text_muted()).size(theme.font_size_small)),
                );
                ui.add_sized(
                    Vec2::new(90.0, CHANNEL_ROW_H),
                    egui::Label::new(RichText::new(role_label(role)).color(theme.text_secondary()).size(theme.font_size_small)),
                );
                ui.add_sized(
                    Vec2::new(110.0, CHANNEL_ROW_H),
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
    ui.horizontal_wrapped(|ui| {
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
                "channel": state.chat.chat_active_channel,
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

    /// One headless frame of the Members tab, tall enough for every row it draws.
    fn members_frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> egui::FullOutput {
        members_frame_with(ctx, theme, state, Vec::new())
    }

    fn members_frame_with(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1400.0, 6000.0))), events, ..Default::default() };
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_members_tab(ui, theme, state, true)));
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

    /// One headless frame of the Channels table, wide enough for all its columns, with `events`.
    fn channels_frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1400.0, 900.0))),
            events,
            ..Default::default()
        };
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_channels_admin(ui, theme, state)));
        })
    }

    fn click_in_channels(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, text: &str) {
        let out = channels_frame(ctx, theme, state, Vec::new());
        let pos = find_text_in_shapes(&out.shapes, text).unwrap_or_else(|| panic!("{text:?} is drawn")).rect.center();
        let m = egui::Modifiers::default();
        channels_frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
        channels_frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        channels_frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    }

    /// WHO CAN READ AND WHO CAN POST, PICKED IN SERVER SETTINGS > CHANNELS (docs/design/
    /// chat-access.md): the table names both columns; #lounge's row shows Members for each; opening
    /// its Who can read picker the way an admin does and choosing Anyone puts Anyone in the row's
    /// draft, and its Who can post picker takes Moderators and admins; the titles' Save applies both
    /// to the channel, sends them as `channel_update`, and says so in a line.
    ///
    /// Seen red 2026-11-02 with the read picker's list left empty (no option drawn): the click on
    /// "Anyone" landed on the hint words that say it, and "Anyone is chosen to read" failed (left:
    /// Members). Seen red 2026-12-19 with Save sending nothing: "Save sends a channel_update".
    #[test]
    fn the_channels_table_sets_who_can_read_and_who_can_post() {
        use humanity_protocol::chat_access::{PostLevel, ReadLevel};
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        let (client, sent) = crate::net::ws_client::WsClient::recording();
        state.chat.ws_client = Some(client);
        state.chat.chat_channels.push(crate::gui::ChatChannel { id: "lounge".into(), name: "lounge".into(), ..Default::default() });
        channels_frame(&ctx, &theme, &mut state, Vec::new());
        let out = channels_frame(&ctx, &theme, &mut state, Vec::new());
        assert!(find_text_in_shapes(&out.shapes, t("chat.level_read_label")).is_some(), "the Who can read column");
        assert!(find_text_in_shapes(&out.shapes, t("chat.level_post_label")).is_some(), "the Who can post column");
        let members = find_text_in_shapes(&out.shapes, t("chat.level_members")).expect("the row's pickers say Members");
        assert_eq!(members.text, t("chat.level_members"), "a picker showing exactly Members (the hints above say it too)");

        click_in_channels(&ctx, &theme, &mut state, t("chat.level_members")); // the first: Who can read
        click_in_channels(&ctx, &theme, &mut state, t("chat.level_anyone"));
        assert_eq!(state.servers.server_settings_channel_drafts["lounge"].read_level, ReadLevel::Anyone, "Anyone is chosen to read");

        click_in_channels(&ctx, &theme, &mut state, t("chat.level_members")); // now only Who can post says Members
        click_in_channels(&ctx, &theme, &mut state, t("chat.level_mods"));
        assert_eq!(state.servers.server_settings_channel_drafts["lounge"].post_level, PostLevel::Mods, "Moderators and admins post");

        click_in_channels(&ctx, &theme, &mut state, t("common.save"));
        let ch = &state.chat.chat_channels[0];
        assert_eq!((ch.read_level, ch.post_level), (ReadLevel::Anyone, PostLevel::Mods), "Save applies both");
        let frames: Vec<serde_json::Value> = sent.try_iter().filter_map(|f| serde_json::from_str(&f).ok()).collect();
        let update = frames.iter().find(|f| f["type"] == "channel_update").expect("Save sends a channel_update");
        assert_eq!((update["read_level"].as_str(), update["post_level"].as_str()), (Some("anyone"), Some("mods")), "with both levels");
        let said = tf("server_settings.page.channels_saved_row", &[("name", &"lounge"), ("what", &format!("{}, {}", t("chat.level_read_label"), t("chat.level_post_label")))]);
        assert_eq!(state.servers.server_settings_channel_lines, vec![StatusLine::done(said)], "a line says what was saved");
    }

    /// Every painted text exactly `words`, with where it is.
    fn texts_exactly(out: &egui::FullOutput, words: &str) -> Vec<egui::Rect> {
        fn walk(shape: &egui::Shape, words: &str, found: &mut Vec<egui::Rect>) {
            match shape {
                egui::Shape::Text(t) if t.galley.text() == words => found.push(t.galley.rect.translate(t.pos.to_vec2())),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, words, found)),
                _ => {}
            }
        }
        let mut found = Vec::new();
        out.shapes.iter().for_each(|cs| walk(&cs.shape, words, &mut found));
        found
    }

    /// ONE SAVE, AT THE END OF THE TITLES, AND COLUMNS THAT LINE UP (2026-12-19). The operator: "Can
    /// we change this channel section to a single save button. We can put the save button at the
    /// end of the row with the column titles. Also you see the column displacement from admins and
    /// moderators? We should fix that." The table draws one Save, on the titles' row after the last
    /// title; every row's Delete, Up and Down start where every other row's do, #announcements'
    /// "Moderators and admins" included; and every row's two pickers start where the other rows'
    /// do. Every check is made before any fails, so a red run names them all.
    ///
    /// Seen red 2026-12-19 on the table as it was (a Save on every row, each cell as wide as what it
    /// held): "one Save for the whole table, not 3", "every row's Delete starts at the same place:
    /// [841.65625, 812.96875, 812.96875]" (#announcements' first) and "every row's Down starts at
    /// the same place: [895.84375, 907.375]". The pickers started in line then (only what came after
    /// #announcements' picker moved); with the Who can read cell left to grow to fit its picker
    /// (`allocate_ui_with_layout`, 40 points narrower than its column), "every row's Who can post
    /// picker starts at the same place, #announcements' Moderators and admins included: [452.1875,
    /// 452.1875, 464.1875]", with Delete and Up out of line too.
    #[test]
    fn the_channels_table_has_one_save_at_the_end_of_its_titles_and_its_columns_line_up() {
        use humanity_protocol::chat_access::{PostLevel, ReadLevel};
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        let ch = |id: &str, read: ReadLevel, post: PostLevel| crate::gui::ChatChannel { id: id.into(), name: id.into(), read_level: read, post_level: post, ..Default::default() };
        state.chat.chat_channels = vec![
            ch("announcements", ReadLevel::Anyone, PostLevel::Mods),
            ch("global", ReadLevel::Anyone, PostLevel::Members),
            ch("lounge", ReadLevel::Members, PostLevel::Members),
        ];
        channels_frame(&ctx, &theme, &mut state, Vec::new());
        let out = channels_frame(&ctx, &theme, &mut state, Vec::new());
        let mut wrong: Vec<String> = Vec::new();

        let saves = texts_exactly(&out, t("common.save"));
        let name_title = texts_exactly(&out, t("server_settings.page.col_name"));
        let federated_title = texts_exactly(&out, t("server_settings.page.col_federated"));
        if saves.len() != 1 {
            wrong.push(format!("one Save for the whole table, not {}", saves.len()));
        } else if let (Some(name), Some(federated)) = (name_title.first(), federated_title.first()) {
            if (saves[0].center().y - name.center().y).abs() > 2.0 {
                wrong.push(format!("Save is on the titles' row: {:?} vs the Name title {:?}", saves[0], name));
            }
            if saves[0].left() <= federated.right() {
                wrong.push(format!("Save comes after the last title: {:?} vs {:?}", saves[0], federated));
            }
        } else {
            wrong.push("the Name and Federated titles are drawn".to_string());
        }

        let lefts = |words: &str| texts_exactly(&out, words).iter().map(|r| r.left()).collect::<Vec<f32>>();
        let lined_up = |xs: &[f32]| xs.windows(2).all(|w| (w[0] - w[1]).abs() < 0.5);
        for (words, rows, what) in [
            (t("common.delete"), 3, "Delete"),
            (t("server_settings.page.channel_up"), 2, "Up"),
            (t("server_settings.page.channel_down"), 2, "Down"),
        ] {
            let xs = lefts(words);
            if xs.len() != rows {
                wrong.push(format!("{rows} rows draw {what}, not {}", xs.len()));
            } else if !lined_up(&xs) {
                wrong.push(format!("every row's {what} starts at the same place: {xs:?}"));
            }
        }
        // Each row's two pickers: the level words on its line (by its Delete's height), left to right.
        let levels = [t("chat.level_anyone"), t("chat.level_members"), t("chat.level_verified"), t("chat.level_mods")];
        let (mut reads, mut posts) = (Vec::new(), Vec::new());
        for delete in texts_exactly(&out, t("common.delete")) {
            let mut xs: Vec<f32> = levels.iter().flat_map(|w| texts_exactly(&out, w)).filter(|r| (r.center().y - delete.center().y).abs() < 6.0).map(|r| r.left()).collect();
            xs.sort_by(f32::total_cmp);
            reads.push(xs.first().copied().unwrap_or(f32::NAN));
            posts.push(xs.get(1).copied().unwrap_or(f32::NAN));
        }
        if !lined_up(&reads) {
            wrong.push(format!("every row's Who can read picker starts at the same place: {reads:?}"));
        }
        if !lined_up(&posts) {
            wrong.push(format!("every row's Who can post picker starts at the same place, #announcements' Moderators and admins included: {posts:?}"));
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// The strongest alpha a painted text exactly `words` is drawn with: lower on a greyed button,
    /// whose colours egui fades (`Ui::disable`).
    fn alpha_of(out: &egui::FullOutput, words: &str) -> Option<u8> {
        fn walk(shape: &egui::Shape, words: &str, best: &mut Option<u8>) {
            match shape {
                egui::Shape::Text(t) if t.galley.text() == words => {
                    let mut colors = vec![t.fallback_color];
                    colors.extend(t.override_text_color);
                    colors.extend(t.galley.rows.iter().flat_map(|r| r.row.visuals.mesh.vertices.iter().map(|v| v.color)));
                    for c in colors.into_iter().filter(|c| *c != Color32::PLACEHOLDER) {
                        *best = Some(best.map_or(c.a(), |b| b.max(c.a())));
                    }
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, words, best)),
                _ => {}
            }
        }
        let mut best = None;
        out.shapes.iter().for_each(|cs| walk(&cs.shape, words, &mut best));
        best
    }

    /// THE ONE SAVE SAVES EVERY CHANGED ROW, AND SAYS HOW EACH WENT (2026-12-19). Save is greyed
    /// while no row has changed. One press with #lounge renamed and #global's name emptied saves
    /// #lounge (applied, sent as `channel_update`, its row showing the channel again) and keeps
    /// #global's typing, with a line per row in the table's order saying what was saved or why not.
    /// Not connected, nothing is applied or sent, and the line says so. Every check is made before
    /// any fails, so a red run names them all.
    ///
    /// Seen red 2026-12-19 with Save never greyed, the not-connected refusal taken out and nothing
    /// sent: "Save is greyed while no row has changed and live once one has (its alpha then and
    /// after: (Some(255), Some(255)))", "one channel_update, for #lounge, with its new name: []",
    /// "not connected, the row is not saved and its line says why: [StatusLine { text:
    /// "#announcements: saved (Who can read).", kind: Success }]" and "not connected, the channel
    /// is left as it was". Seen red 2026-12-24 with the heading left out of what is sent, and with the
    /// time: "one channel_update, for #lounge, with its new name, pinned text, time and heading".
    #[test]
    fn one_save_saves_every_changed_row_and_says_how_each_went() {
        use humanity_protocol::chat_access::{PostLevel, ReadLevel};
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        let (client, sent) = crate::net::ws_client::WsClient::recording();
        state.chat.ws_client = Some(client);
        let ch = |id: &str, read: ReadLevel, post: PostLevel| crate::gui::ChatChannel { id: id.into(), name: id.into(), read_level: read, post_level: post, ..Default::default() };
        state.chat.chat_channels = vec![
            ch("announcements", ReadLevel::Anyone, PostLevel::Mods),
            ch("global", ReadLevel::Anyone, PostLevel::Members),
            ch("lounge", ReadLevel::Members, PostLevel::Members),
        ];
        let draft = |name: &str, read: ReadLevel, post: PostLevel| crate::gui::ChannelDraft { name: name.into(), read_level: read, post_level: post, ..Default::default() };
        let mut wrong: Vec<String> = Vec::new();

        channels_frame(&ctx, &theme, &mut state, Vec::new());
        let idle = channels_frame(&ctx, &theme, &mut state, Vec::new());
        state.servers.server_settings_channel_drafts.insert("lounge".into(), crate::gui::ChannelDraft { pinned_text: " Games and rest. ".into(), keep_minutes: Some(15), heading: "The ship ".into(), ..draft("lounge-and-games", ReadLevel::Members, PostLevel::Members) });
        let live = channels_frame(&ctx, &theme, &mut state, Vec::new());
        match (alpha_of(&idle, t("common.save")), alpha_of(&live, t("common.save"))) {
            (Some(greyed), Some(lit)) if greyed < lit => {}
            other => wrong.push(format!("Save is greyed while no row has changed and live once one has (its alpha then and after: {other:?})")),
        }

        // Its messages kept 15 minutes instead of the server's year: what goes at once is said first.
        let goes = tf("keep_time.shorter_room", &[("name", &"lounge"), ("time", &"15 minutes")]);
        if find_text_in_shapes(&idle.shapes, &goes).is_some() || find_text_in_shapes(&live.shapes, &goes).is_none() {
            wrong.push(format!("before Save, and only then, it says: {goes}"));
        }

        // #global's name emptied too: one press saves #lounge and says why not #global.
        state.servers.server_settings_channel_drafts.insert("global".into(), draft("  ", ReadLevel::Anyone, PostLevel::Members));
        click_in_channels(&ctx, &theme, &mut state, t("common.save"));
        let said = vec![
            StatusLine::problem(tf("server_settings.page.channels_not_saved_row", &[("name", &"global"), ("why", &t("server_settings.page.channels_not_saved_no_name"))])),
            StatusLine::done(tf("server_settings.page.channels_saved_row", &[("name", &"lounge-and-games"), ("what", &[t("server_settings.page.col_name"), t("server_settings.page.pinned_text"), t("keep_time.label"), t("server_settings.page.heading")].join(", "))])),
        ];
        if state.servers.server_settings_channel_lines != said {
            wrong.push(format!("a line per row, in the table's order: {:?}", state.servers.server_settings_channel_lines));
        }
        let lounge = &state.chat.chat_channels[2];
        if (lounge.name.as_str(), lounge.pinned_text.as_str(), lounge.keep_minutes, lounge.heading.as_str()) != ("lounge-and-games", "Games and rest.", Some(15), "The ship") {
            wrong.push(format!("#lounge is renamed and has its pinned text, its time and its heading: {lounge:?}"));
        }
        if state.servers.server_settings_channel_drafts.contains_key("lounge") {
            wrong.push("#lounge's row shows the channel again (its draft is gone)".to_string());
        }
        if state.servers.server_settings_channel_drafts.get("global").map(|d| d.name.as_str()) != Some("  ") {
            wrong.push("#global keeps what was typed".to_string());
        }
        let updates: Vec<serde_json::Value> = sent.try_iter().filter_map(|f| serde_json::from_str::<serde_json::Value>(&f).ok()).filter(|f| f["type"] == "channel_update").collect();
        if updates.len() != 1 || updates[0]["channel_id"] != "lounge" || updates[0]["name"] != "lounge-and-games" || updates[0]["pinned_text"] != "Games and rest." || updates[0]["keep_minutes"] != 15 || updates[0]["heading"] != "The ship" {
            wrong.push(format!("one channel_update, for #lounge, with its new name, pinned text, time and heading: {updates:?}"));
        }

        // Not connected: nothing is applied, and the line says why.
        state.chat.ws_client = None;
        state.servers.server_settings_channel_drafts.remove("global");
        state.servers.server_settings_channel_drafts.insert("announcements".into(), draft("announcements", ReadLevel::Members, PostLevel::Mods));
        click_in_channels(&ctx, &theme, &mut state, t("common.save"));
        let offline = vec![StatusLine::problem(tf("server_settings.page.channels_not_saved_row", &[("name", &"announcements"), ("why", &t("server_settings.page.channels_not_saved_offline"))]))];
        if state.servers.server_settings_channel_lines != offline {
            wrong.push(format!("not connected, the row is not saved and its line says why: {:?}", state.servers.server_settings_channel_lines));
        }
        if state.chat.chat_channels[0].read_level != ReadLevel::Anyone {
            wrong.push("not connected, the channel is left as it was".to_string());
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// A PICKER'S COLUMN HOLDS ITS LONGEST CHOICE: each Who can read and Who can post choice, drawn
    /// as a picker with no width of its own, fits the column `channel_columns` gives it, so no
    /// picker is wider than the others in its column.
    ///
    /// Seen red 2026-12-19 with the picker's arrow left out of its column's width: "Members needs
    /// 92.2 points; its column is 80.9" and "Moderators and admins needs 180.7 points; its column is
    /// 168.7".
    #[test]
    fn a_pickers_column_holds_its_longest_choice() {
        use crate::gui::pages::chat::access::{post_word, read_word};
        use humanity_protocol::chat_access::{PostLevel, ReadLevel};
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let words: Vec<(usize, &str)> = ReadLevel::ALL.iter().map(|l| (1, read_word(*l))).chain(PostLevel::ALL.iter().map(|l| (2, post_word(*l)))).collect();
        let mut wrong: Vec<String> = Vec::new();
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0))), ..Default::default() };
        let _ = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    let cols = channel_columns(ui, &theme);
                    for (i, (col, word)) in words.iter().enumerate() {
                        let natural = egui::ComboBox::from_id_salt(("natural", i))
                            .width(0.0)
                            .wrap_mode(egui::TextWrapMode::Extend)
                            .selected_text(*word)
                            .show_ui(ui, |_| {})
                            .response
                            .rect
                            .width();
                        if natural > cols[*col] + 0.01 {
                            wrong.push(format!("{word} needs {natural:.1} points; its column is {:.1}", cols[*col]));
                        }
                    }
                });
            });
        });
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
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
