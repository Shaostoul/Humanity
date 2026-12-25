//! The chat page's LEFT RAIL: the column of collapsible sections that decides
//! what the centre panel is showing.
//!
//! Top to bottom it is the connect box (only while disconnected), the
//! scratchpad row, the Notices row (chat/notices.rs, 2026-12-18), Direct
//! Messages, Groups, Commons, and Servers, and under an
//! expanded server its channel list with the add/edit/pin affordances. Picking
//! any row in here is the page's one way of setting `chat_active_channel`,
//! which is why the whole rail is one cluster rather than several: every
//! section is a different shape of the same act.
//!
//! Extracted VERBATIM from `gui/pages/chat.rs` (file-size ratchet), which stood
//! at 9,053 lines against an 8,000 budget. Second of four clusters out in that
//! pass, and the largest. The only delta beyond the move is one `pub(super)`
//! on `draw_left_panel`, whose caller (`draw`, the page frame) stayed behind.
//!
//! WHAT IS IN HERE, and why each piece belongs with the others:
//!
//!   * `draw_left_panel` is the frame: it fixes the rail's width against the
//!     lock button, then calls the sections in order.
//!   * `draw_scratchpad_row` is the always-present private note channel.
//!   * `draw_dm_section` lists conversations newest first and opens one from
//!     the LOCAL encrypted store (sealed sender: the relay keeps no history).
//!   * `draw_groups_section` lists the P2P groups. The network and crypto work
//!     behind those rows lives in the sibling `p2p_groups.rs`; this file only
//!     draws them and asks.
//!   * `draw_servers_section`, `ServerRowSpec`, `ServerRowOut` and
//!     `draw_server_row` are the saved-server list. The spec/out pair exists so
//!     one row can be drawn identically whether it is the active server or a
//!     saved one, with the row reporting back what the user did instead of
//!     mutating state mid-draw.
//!   * `draw_active_server_entry` is the expanded server: its channel list,
//!     unread marks, and the per-channel menus.
//!   * Every room row, under the active server and under every other one, is
//!     drawn by ONE drawer, `channel_row::draw_room_row` (BUG-242, 2026-11-03:
//!     the two paths had drifted into a tight list and a loose one); the two
//!     callers here only decide what a click means.
//!
//! `draw_commons_section` deliberately stayed in `chat.rs`: it is drawn here
//! but it belongs to the commons helpers (`commons_rooms`, `open_commons_room`,
//! `commons_room_read_only`) that the centre panel reads too. This file reaches
//! it through `use super::*`, which also brings in the page's imports and the
//! shared section-header and colour helpers, so nothing had to be widened.

use super::*;
use crate::gui::{connect_target, OFFICIAL_SERVER};
use humanity_core::i18n::{t, t_marked, tf};

// ─────────────────────────────── LEFT PANEL ───────────────────────────────

// `pub(super)` only because its caller (`draw`, the page frame) stayed in
// `chat.rs`; it was private when the two lived in one file.
pub(crate) fn draw_left_panel(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let is_connected = state.chat.ws_client.as_ref().map_or(false, |c| c.is_connected());

    // Show connect UI only when disconnected (no separate connection bar when connected)
    if !is_connected {
        Frame::NONE
            .fill(theme.bg_card())
            .inner_margin(egui::Margin::symmetric(8, 8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    let dot_sz = theme.status_dot_size;
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(dot_sz), egui::Sense::hover());
                    ui.painter().circle_filled(rect.center(), dot_sz / 2.0, theme.danger());
                    ui.label(
                        RichText::new(t("chat.left_panel.not_connected"))
                            .size(theme.font_size_body)
                            .color(theme.danger())
                            .strong(),
                    );
                });
                ui.add_space(4.0);

                // Full-PQ: if the seed is locked (encrypted on disk, not in
                // memory), surface a prominent unlock affordance and SHORT-
                // CIRCUIT the rest of the connect panel. Without this the
                // user sees a Connect button that silently no-ops because
                // the limited-mode connect guard refuses without a seed.
                let identity_locked = state.identity.identity_keys.is_none()
                    && !state.identity.encrypted_private_key.is_empty();
                if identity_locked {
                    ui.label(
                        RichText::new(t("chat.left_panel.identity_locked"))
                            .size(theme.font_size_body)
                            .color(theme.warning())
                            .strong(),
                    );
                    widgets::glossary_words(ui, theme, t_marked("chat.left_panel.identity_locked_body"), theme.font_size_small, theme.text_muted());
                    ui.add_space(6.0);
                    // v0.278.0: route to PIN modal if the user has set up
                    // KeychainPin mode — otherwise it's the classic
                    // passphrase modal. Keychain mode auto-unlocked at
                    // startup; if it failed (keychain gone), this button
                    // falls back to the passphrase modal which is the
                    // recovery path.
                    let (btn_label, target_mode) = match state.identity.auto_unlock_mode {
                        humanity_core::auto_unlock::AutoUnlockMode::KeychainPin if !state.identity.pin_encrypted_seed.is_empty() => {
                            (t("chat.page.unlock_pin"), crate::gui::PassphraseMode::PinUnlock)
                        }
                        _ => (t("chat.page.unlock_passphrase"), crate::gui::PassphraseMode::Unlock),
                    };
                    if widgets::Button::primary(btn_label).full_width().hint("chat.left_panel.unlock_hint").show(ui, theme) {
                        state.identity.passphrase_needed = true;
                        state.identity.passphrase_mode = target_mode;
                    }
                    ui.add_space(4.0);
                    widgets::glossary_words(ui, theme, t_marked("chat.left_panel.no_passphrase"), theme.font_size_small, theme.text_muted());
                    // Skip the server/name/Connect form below — it can't help.
                    return;
                }

                // No server is written here (BUG-160): an empty address shows the official
                // server as a suggestion in the field, and Connect uses it (`connect_target`).
                // Nor is a name: with the box empty, Connect signs in without one, and a server that
                // knows this person says theirs.

                // This identity erased its account on the server Connect dials (BUG-135; the
                // official server for an empty field, BUG-160): the app no longer dials it by
                // itself, so say what the button below does there (signs up again), or, when
                // the erase did not finish, to erase again.
                if let Some(note) = state.erase_note(connect_target(&state.servers.server_url)) {
                    ui.label(
                        RichText::new(note)
                            .size(theme.font_size_small)
                            .color(theme.warning()),
                    );
                    ui.add_space(4.0);
                }

                ui.label(RichText::new(t("chat.left_panel.server_label")).size(theme.font_size_small).color(theme.text_muted()));
                let field = ui.add(
                    egui::TextEdit::singleline(&mut state.servers.server_url)
                        .hint_text(OFFICIAL_SERVER)
                        .desired_width(ui.available_width() - 24.0)
                        .font(egui::TextStyle::Small),
                )
                .hint("chat.left_panel.server_field_hint");
                // An address being typed is dialled by Connect, not letter by letter (BUG-160).
                if field.changed() {
                    state.hold_dialling_until_connect();
                }
                ui.add_space(2.0);
                ui.label(RichText::new(t("chat.left_panel.name_label")).size(theme.font_size_small).color(theme.text_muted()));
                // A name may hold emoji: drawn as the pack's pictures (emoji.md rung 5).
                widgets::emoji::text_box::show(
                    egui::TextEdit::singleline(&mut state.profile.user_name)
                        .desired_width(ui.available_width() - 24.0)
                        .font(egui::TextStyle::Small)
                        .layouter(&mut widgets::emoji::text_box::in_font(egui::TextStyle::Small, false)),
                    ui,
                )
                .response
                .response
                .hint("chat.left_panel.name_field_hint");
                ui.add_space(4.0);

                if widgets::Button::primary(t("chat.left_panel.connect")).full_width().hint("chat.left_panel.connect_hint").show(ui, theme) {
                    // Full-PQ guard: refuse to connect with a locked seed —
                    // it would register a keyless name-squatter on the relay.
                    if state.identity.identity_keys.is_none() {
                        state.chat.ws_status = t("chat.left_panel.unlock_first").to_string();
                    } else if crate::engine::warnings::holds_own_phrase(state, &[&state.profile.user_name]) {
                        state.chat.ws_status = crate::net::warnings::guard_line().to_string(); // step F: the name is sent at connect
                        state.profile.user_name = crate::config::AppConfig::load().user_name; // back to the name last saved
                    } else {
                        // The server the note above was about: the field's address, or for
                        // an empty field the official server, its suggestion (BUG-160).
                        state.servers.server_url = connect_target(&state.servers.server_url).to_string();
                        let ws_url = derive_ws_url(&state.servers.server_url);
                        let name = crate::gui::pages::own_name::entered(state);
                        let pubkey = if state.profile.profile_public_key.is_empty() {
                            generate_random_hex_key()
                        } else {
                            state.profile.profile_public_key.clone()
                        };
                        log::info!("Connecting to {} as {} (key: {})", ws_url, name, humanity_core::text::prefix(&pubkey, 8));
                        // If another server's live state is still resident
                        // (dropped socket, message buffer), park it under
                        // the URL it was dialed for before dialing the new
                        // one, so nothing is lost or mis-filed.
                        if norm_server_url(&state.chat.connected_server_url)
                            != norm_server_url(&state.servers.server_url)
                        {
                            let target = state.servers.server_url.clone();
                            state.park_active_connection();
                            state.servers.server_url = target;
                        }
                        // Connecting after an erase is the person signing up there again
                        // (BUG-135): only then does this identify say so, and the relay, which
                        // remembers the erase for a while, signs nothing up without it.
                        let url = state.servers.server_url.clone();
                        let connect = if state.take_sign_up_again(&url) {
                            crate::net::ws_client::WsClient::connect_signing_up_again
                        } else {
                            crate::net::ws_client::WsClient::connect_with_key_card
                        };
                        // Full-PQ: manual Connect must advertise the Kyber key too.
                        state.chat.ws_client = Some(connect(&ws_url, &name, &pubkey, &state.identity.own_key_card));
                        state.chat.connected_server_url = state.servers.server_url.clone();
                        // Fresh socket: identify handshake not yet complete (v0.794).
                        state.chat.ws_identified = false;
                        state.chat.dm_fetch = Default::default();
                        state.chat.ws_status = t("chat.left_panel.connecting").to_string();
                        state.chat.ws_manually_disconnected = false;
                        state.servers.server_field_draft = false; // the typed address is dialled now
                        state.chat.ws_reconnect_timer = 0.0;
                        state.chat.ws_reconnect_delay = 5.0;
                        state.chat.ws_reconnect_attempts = 0;
                        state.save_settings();
                    }
                }
            });
    }

    // ── Scrollable section area ──
    // Thin floating scrollbar, matching the right rail (operator field
    // test 4: the left bar sat permanently wide because the full-width
    // interactive rows underneath kept its hover-expansion latched).
    ui.spacing_mut().scroll = egui::style::ScrollStyle::thin();
    let reduce = state.prefs.settings.reduce_motion; // a finger's flick keeps the list going (widgets/fling.rs)
    crate::gui::widgets::fling::vertical(ui, "chat_left_scroll", reduce, ScrollArea::vertical().auto_shrink([false, false]), |ui| {
            // ── Scratchpad (local-only, above everything) ──
            draw_scratchpad_row(ui, theme, state);
            // ── The Notices, this device's too, under it (chat/notices.rs) ──
            super::notices::draw_row(ui, theme, state);

            super::protected::draw_sidebar_line(ui, theme, state); // step G's line, then the DMs Section (red tint)
            draw_dm_section(ui, theme, state);
            super::reach::draw_requests_section(ui, theme, state); // only when someone asked (step B)

            // ── Groups Section (green tint) ──
            draw_groups_section(ui, theme, state);

            // ── Commons Section: federated rooms carried by 2+ of my
            //    servers, each rendered once (federation-ux.md) ──
            draw_commons_section(ui, theme, state);

            // ── Servers Section (blue tint) ──
            draw_servers_section(ui, theme, state);
        });
}

/// Local scratchpad channel - not attached to any server/group/DM.
fn draw_scratchpad_row(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let is_active = state.chat.chat_active_channel == "scratchpad";
    // A line of the body text tall, as every sidebar row is (chat/channel_row.rs, BUG-243).
    let row_height = super::channel_row::text_row_height(ui, theme);
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), row_height),
        egui::Sense::click(),
    );
    let resp = resp.hint("chat.left_panel.scratchpad_hint");

    if ui.is_rect_visible(rect) {
        // Active row = a wash of the scratchpad's own identity accent; hover /
        // rest fall back to the shared surface tokens. All three follow the
        // theme, so a restyle takes the scratchpad with it.
        let sp = theme.scratchpad_accent();
        let bg = if is_active {
            crate::gui::theme::translucent(sp, 70)
        } else if resp.hovered() {
            theme.bg_tertiary()
        } else {
            theme.bg_card()
        };
        ui.painter().rect_filled(rect, 0.0, bg);

        if is_active {
            let bar = egui::Rect::from_min_size(rect.min, Vec2::new(theme.row_accent_width, rect.height()));
            ui.painter().rect_filled(bar, 0.0, sp);
        }

        let text_color = if is_active { theme.text_primary() } else { theme.text_secondary() };
        ui.painter().text(
            egui::pos2(rect.left() + theme.item_padding + 2.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            t("chat.left_panel.scratchpad"),
            egui::FontId::proportional(theme.body_size),
            text_color,
        );
    }

    if resp.clicked() {
        super::phone::room_tapped(ui.ctx()); // a phone closes the rooms list on any tap
    }
    if resp.clicked() && state.chat.chat_active_channel != "scratchpad" {
        // Only clear+refetch when actually switching contexts. Re-clicking the
        // active row is a no-op (BUG-035 — used to nuke local-echoed unsent text).
        state.chat.chat_active_channel = "scratchpad".to_string();
        state.chat.chat_messages.clear();
        crate::engine::dm::load_scratchpad(state); // its kept notes (10m R10)
        state.chat.history_fetched = false;
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

// ── DMs Section ──

fn draw_dm_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // Sort DMs alphabetically (case-insensitive) by partner name. Operator
    // feedback 2026-05-15 — "alphabetical first, drag-and-drop later if
    // needed." Done in-place at the top of each render fn so the order is
    // stable across updates without each WS handler having to re-sort.
    // O(n log n) on a small Vec; negligible cost.
    state.chat.chat_dms.sort_by(|a, b| a.user_name.to_lowercase().cmp(&b.user_name.to_lowercase()));

    let collapsed = state.chat.chat_dm_collapsed;
    let dm_count = state.chat.chat_dms.len();
    let display_limit = state.chat.chat_dm_display_limit;

    // Capture the cog's rect from inside the closure so the floating
    // popup below knows where to anchor. Cell because Rect: Copy and we
    // need interior mutability across the closure boundary.
    let cog_rect_cell: std::cell::Cell<Option<egui::Rect>> = std::cell::Cell::new(None);
    let mut dm_cog_clicked = false;
    if tinted_section_header_with_buttons(
        ui,
        theme,
        &tf("chat.left_panel.dms_section", &[("count", &dm_count)]),
        collapsed,
        theme.dm_bg(),
        |ui| {
            let (cog_rect, cog_resp) = crate::gui::widgets::icons::icon_button(ui, 14.0);
            let cog_color = if cog_resp.hovered() { theme.text_strong() } else { theme.text_muted() };
            crate::gui::widgets::icons::paint_cog(ui.painter(), cog_rect, cog_color);
            cog_rect_cell.set(Some(cog_rect));
            if cog_resp.called(t("chat.left_panel.dm_settings")).hint("chat.left_panel.dm_settings_hint").clicked() {
                dm_cog_clicked = true;
            }
        },
    ) {
        state.chat.chat_dm_collapsed = !state.chat.chat_dm_collapsed;
        state.save_settings();
    }
    // Toggle popup open state on cog click.
    if dm_cog_clicked {
        state.chat.dm_settings_popup_open = !state.chat.dm_settings_popup_open;
        // First time this popup opens this session, fetch the real prefs from the server
        // (relay + web already support this fully -- see GuiState.chat.notif_dm_enabled doc
        // comment) so the toggle below reflects reality instead of the client-side default.
        if state.chat.dm_settings_popup_open && !state.chat.notif_prefs_loaded {
            if let Some(ref client) = state.chat.ws_client {
                if client.is_connected() {
                    let msg = serde_json::json!({ "type": "get_notification_prefs" });
                    client.send(&msg.to_string());
                }
            }
        }
    }
    // Render the popup as a manual floating Area anchored to the cog.
    // Bypassing egui::popup_below_widget because that machinery uses
    // CloseOnClick which fires on the SAME FRAME as the trigger click,
    // making the popup flicker on for one frame then disappear
    // (operator bug 2026-05-08). Manual Area + close-outside check
    // that explicitly excludes the trigger click frame is reliable.
    if state.chat.dm_settings_popup_open {
        if let Some(cog_rect) = cog_rect_cell.get() {
            // The page's own drop-down (layer 40, gui/layers.rs).
            let popup_resp = crate::gui::layers::area(ui.ctx(), egui::Id::unique("dm_settings_popup"), crate::gui::layers::Layer::PageFloat)
                .fixed_pos(egui::pos2(cog_rect.left() - 100.0, cog_rect.bottom() + 4.0))
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style())
                        .show(ui, |ui| {
                            ui.set_min_width(140.0);
                            ui.label(RichText::new(t("chat.left_panel.dm_settings")).size(theme.font_size_body).color(theme.text_primary()).strong());
                            ui.separator();
                            // Press-and-HOLD (5s): wipes local DM history on THIS
                            // device; unrecoverable unless another device has it.
                            if hold_to_confirm_button(
                                ui,
                                theme,
                                egui::Id::unique("dm_clear_all_hold"),
                                t("chat.left_panel.clear_dms"),
                                t("chat.left_panel.clear_dms_holding"),
                                5.0,
                                t("chat.left_panel.clear_dms_tip"),
                            ) {
                                state.chat.chat_dms.clear();
                                state.chat.dm_settings_popup_open = false;
                            }
                            // Sealed-sender privacy control: delete every
                            // envelope currently queued for us server-side.
                            // (They auto-expire after the server's TTL
                            // anyway; this is the immediate scrub. Local
                            // history on this device is untouched.)
                            // Press-and-HOLD (5s) to fire: this scrubs the SERVER
                            // mailbox for every device you have not synced yet, so
                            // a single click is far too easy to fat-finger.
                            if hold_to_confirm_button(
                                ui,
                                theme,
                                egui::Id::unique("dm_purge_hold"),
                                t("chat.left_panel.purge_mailbox"),
                                t("chat.left_panel.purge_mailbox_holding"),
                                5.0,
                                t("chat.left_panel.purge_mailbox_tip"),
                            ) {
                                if let Some(ref client) = state.chat.ws_client {
                                    if client.is_connected() {
                                        client.send(&serde_json::json!({ "type": "dm_purge" }).to_string());
                                    }
                                }
                                state.chat.dm_settings_popup_open = false;
                            }
                            // The synced DM switch, the same one as Settings > Notifications, sent
                            // to every server signed in to (settings/notifications.rs). It waits
                            // for the server's answer (asked when this popup opened): until then
                            // it would flip the defaults, not what the person chose.
                            let loaded = state.chat.notif_prefs_loaded;
                            let dm_notif_label = if !loaded {
                                humanity_core::i18n::t("notifications.dm_wait")
                            } else if state.chat.notif_dm_enabled {
                                humanity_core::i18n::t("notifications.dm_on")
                            } else {
                                humanity_core::i18n::t("notifications.dm_off")
                            };
                            let hint = if loaded { "notifications.kind_dm_hint" } else { "notifications.dm_wait_hint" };
                            if ui.add_enabled(loaded, egui::Button::new(dm_notif_label)).hint(hint).clicked() {
                                state.chat.notif_dm_enabled = !state.chat.notif_dm_enabled;
                                crate::gui::pages::settings::notifications::send_synced(state);
                                state.chat.dm_settings_popup_open = false;
                            }
                            // How much of each message the list shows (chat/dm_rows.rs), the same
                            // choice as Settings > Privacy; the popup stays open to show it.
                            ui.separator();
                            ui.label(RichText::new(humanity_core::i18n::t("chat.dm_preview_title")).size(theme.font_size_small).color(theme.text_secondary()).strong());
                            if let Some(lines) = super::dm_rows::picker(ui, theme, state.prefs.settings.dm_preview_lines) {
                                state.prefs.settings.dm_preview_lines = lines;
                                state.prefs.settings_dirty = true;
                            }
                        });
                });
            // Close-on-click-outside — but ignore the trigger-click frame
            // so opening doesn't immediately close. Click is "outside" if
            // it lands neither in the popup's rect nor on the cog.
            if !dm_cog_clicked {
                let click_outside = ui.ctx().input(|i| {
                    i.pointer.any_click() && i.pointer.interact_pos().map_or(false, |pos| {
                        !popup_resp.response.rect.contains(pos) && !cog_rect.contains(pos)
                    })
                });
                if click_outside {
                    state.chat.dm_settings_popup_open = false;
                }
            }
        }
    }

    if !collapsed {
        Frame::NONE
            .fill(theme.dm_bg())
            .inner_margin(egui::Margin::symmetric(0, 1))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                if state.chat.chat_dms.is_empty() {
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        ui.label(
                            RichText::new(t("chat.left_panel.no_dms"))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                    });
                    ui.add_space(4.0);
                }

                let dms = state.chat.chat_dms.clone();
                let visible_dms: Vec<_> = if display_limit > 0 && dms.len() > display_limit {
                    dms.iter().take(display_limit).collect()
                } else {
                    dms.iter().collect()
                };

                for dm in &visible_dms {
                    let dm_channel = format!("dm:{}", dm.user_key);
                    let is_active = state.chat.chat_active_channel == dm_channel;

                    // Channel-row style DM entry. Under the name, as much of the last message
                    // as the person chose (chat/dm_rows.rs: names only, one line or two), and
                    // the row grows by what it shows (v0.715; the choice 2026-11-03).
                    let preview_color = if dm.unread { theme.text_secondary() } else { theme.text_muted() };
                    let preview_w = ui.available_width() - (theme.item_padding + 2.0) - 10.0;
                    let lines = super::dm_rows::preview_lines(state);
                    let preview = super::dm_rows::preview(ui, theme, &dm.last_message, preview_w, lines, preview_color);
                    let has_preview = preview.is_some();
                    // The name's line is a line of the body text tall, as a room row is
                    // (chat/channel_row.rs, BUG-242): the theme's row height alone is shorter
                    // than the name, which packed a list of names only together.
                    let name_h = super::channel_row::text_row_height(ui, theme);
                    let row_height = match &preview {
                        Some(galley) => name_h + galley.size().y + 2.0 * theme.spacing_xs,
                        None => name_h,
                    };
                    let (full_rect, response) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), row_height),
                        egui::Sense::click(),
                    );
                    let response = response.hint("chat.left_panel.dm_row_hint");

                    if ui.is_rect_visible(full_rect) {
                        let bg = if is_active || response.hovered() {
                            theme.dm_row_hover()
                        } else {
                            theme.dm_row_bg()
                        };
                        ui.painter().rect_filled(full_rect, 0.0, bg);

                        // Active indicator bar, in the DM lane's identity accent.
                        if is_active {
                            let bar = egui::Rect::from_min_size(full_rect.min, Vec2::new(theme.row_accent_width, full_rect.height()));
                            ui.painter().rect_filled(bar, 0.0, theme.dm_accent());
                        }

                        let mut cursor_x = full_rect.left() + theme.item_padding + 2.0;
                        // With a preview, the name sits on the upper line and
                        // the preview on the lower; without, name is centered.
                        let cy = if has_preview {
                            full_rect.top() + name_h * 0.5
                        } else {
                            full_rect.center().y
                        };

                        // Unread dot
                        if dm.unread {
                            let dot_r = theme.status_dot_size * 0.375;
                            ui.painter().circle_filled(egui::pos2(cursor_x + dot_r, cy), dot_r, theme.danger());
                            cursor_x += dot_r * 2.0 + 3.0;
                        }

                        // DM icon prefix + user name (like "@ username"), in their own colour
                        let ink = if is_active || dm.unread { theme.text_primary() } else { theme.text_secondary() };
                        let name_color = super::person_color::hue_of_key(&dm.user_key).map_or(ink, |h| theme.people_on(&[theme.dm_row_bg(), theme.dm_row_hover()]).name(h));
                        // Emoji in the name as the pack's pictures (widgets/emoji/inline.rs `text`).
                        widgets::emoji::text(
                            ui.painter(),
                            egui::pos2(cursor_x, cy),
                            egui::Align2::LEFT_CENTER,
                            &format!("@ {}", dm.user_name),
                            egui::FontId::proportional(theme.body_size),
                            name_color,
                        );
                        // A muted conversation (rung 2) shows the server row's muted mark at its end.
                        if let Some(until) = super::mute_menu::person_mute(state, &dm_channel) {
                            let at = egui::pos2(full_rect.right() - 10.0, cy);
                            super::mute_menu::paint_muted_mark(ui, at, theme.text_muted(), egui::Id::unique(("dm_muted_mark", &dm.user_key)), until);
                        }

                        // The last message's preview: as many lines as the person chose, cut with
                        // an ellipsis at the row's width, line breaks flattened (chat/dm_rows.rs).
                        if let Some(galley) = preview {
                            let at = egui::pos2(full_rect.left() + theme.item_padding + 2.0, full_rect.top() + name_h);
                            ui.painter().galley(at, galley, preview_color);
                        }
                    }

                    if response.clicked() {
                        super::phone::room_tapped(ui.ctx());
                    }
                    if response.clicked() && state.chat.chat_active_channel != dm_channel {
                        // History loads from the LOCAL encrypted store —
                        // the relay keeps no DM history (sealed-sender).
                        open_dm_conversation(state, &dm.user_key);
                    }
                    if response.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    // Right-click context menu on DMs
                    response.context_menu(|ui| {
                        if ui.button(t("chat.left_panel.view_profile")).hint("chat.left_panel.view_profile_hint").clicked() {
                            // With the name the row shows (BUG-244: this set only the key, so the
                            // card drew no name, or the last person's).
                            super::modals::open_profile(state, &dm.user_key, &dm.user_name);
                        }
                        if ui.button(RichText::new(t("chat.left_panel.close_conversation")).color(theme.danger())).hint("chat.left_panel.close_conversation_hint").clicked() {
                            state.chat.chat_dms.retain(|d| d.user_key != dm.user_key);
                            // Also delete from the local store — the sidebar
                            // is rebuilt from it, so a retain() alone would
                            // resurrect the row on the next DM event.
                            if let Some(store) = state.chat.dm_store.as_mut() {
                                store.delete_conversation(&dm.user_key);
                                store.save();
                            }
                            if state.chat.chat_active_channel == format!("dm:{}", dm.user_key) {
                                state.chat.chat_active_channel = humanity_protocol::chat_access::MAIN_CHANNEL.to_string();
                            }
                        }
                        // Mute conversation (rung 2, chat/mute_menu.rs): the person, on every server.
                        ui.separator();
                        super::mute_menu::person_items(ui, theme, state, &dm_channel);
                    });
                }
            });
    }
}

// ── Groups Section ──

fn draw_groups_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // NOTE: first-render population is handled by the BACKGROUND list refresh at
    // the top of draw() (spawn_groups_list_refresh, which fires when
    // p2p_groups_last_fetch is None). We deliberately do NOT do a synchronous
    // fetch here — that blocked the UI thread on the first open of the Groups
    // section. The background path runs before this panel each frame, so the
    // list is requested without ever freezing the render loop.

    // Sort groups alphabetically by name (see draw_dm_section for rationale).
    state.chat.p2p_groups.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    let collapsed = state.chat.chat_groups_collapsed;
    let group_count = state.chat.p2p_groups.len();

    // Track button clicks from the header.
    // Note: the Groups-level "settings" cog was REMOVED in v0.223
    // (operator feedback 2026-05-12 — "The settings button does nothing
    // ... Group notifications are handled per group. Rearranging groups
    // can be done by simply dragging and dropping..."). Only the
    // Create + Join buttons remain.
    let mut create_clicked = false;
    let mut join_clicked = false;

    if tinted_section_header_with_buttons(
        ui,
        theme,
        &tf("chat.left_panel.groups_section", &[("count", &group_count)]),
        collapsed,
        theme.group_bg(),
        |ui| {
            // + button (create group)
            {
                let (plus_rect, plus_resp) = crate::gui::widgets::icons::icon_button(ui, 14.0);
                let plus_color = if plus_resp.hovered() { theme.text_strong() } else { theme.text_secondary() };
                crate::gui::widgets::icons::paint_plus(ui.painter(), plus_rect, plus_color);
                if plus_resp.called(t("chat.modals.create_group_title")).hint("chat.left_panel.create_group_hint").clicked() {
                    create_clicked = true;
                }
            }
            // Join button (arrow icon)
            {
                let (arrow_rect, arrow_resp) = crate::gui::widgets::icons::icon_button(ui, 14.0);
                let arrow_color = if arrow_resp.hovered() { theme.text_strong() } else { theme.text_muted() };
                crate::gui::widgets::icons::paint_arrow_right(ui.painter(), arrow_rect, arrow_color);
                if arrow_resp.called(t("chat.modals.join_group_title")).hint("chat.left_panel.join_group_hint").clicked() {
                    join_clicked = true;
                }
            }
        },
    ) {
        state.chat.chat_groups_collapsed = !state.chat.chat_groups_collapsed;
        state.save_settings();
    }

    if create_clicked {
        state.chat.show_create_group_modal = true;
        state.chat.new_group_name.clear();
        state.chat.new_group_share_history = false; // default to private each open
    }
    if join_clicked {
        state.chat.show_join_group_modal = true;
        state.chat.join_group_invite_code.clear();
    }

    if !collapsed {
        Frame::NONE
            .fill(theme.group_bg())
            .inner_margin(egui::Margin::symmetric(0, 1))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;

                let any_org = super::org_chat::draw_group_rows(ui, theme, state); // my organisations' chats (rung 3g)
                if state.chat.p2p_groups.is_empty() && !any_org {
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        ui.label(
                            RichText::new(t("chat.left_panel.no_groups"))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                    });
                    ui.add_space(4.0);
                }

                // P2P (signed-object) groups — rendered above legacy ones.
                // Left-click switches the main chat to the group, exactly like
                // clicking a channel (no modal): the active channel becomes
                // "p2pgroup:<id>" and the decrypted message log renders in the
                // center panel. The active row is highlighted; clicking it runs
                // the full enter (rekey-if-creator + epoch fetch + decrypt).
                let p2p_clone = state.chat.p2p_groups.clone();
                let mut open_p2p_id: Option<String> = None;
                // Deferred popup actions (applied after the loop to avoid
                // borrowing `state` while iterating the cloned list).
                let mut p2p_copy_invite: Option<(String, String)> = None; // (gid, name)
                let mut p2p_leave_gid: Option<String> = None;
                let mut p2p_disband_gid: Option<String> = None;
                let p2p_ctx_time = ui.ctx().input(|i| i.time);
                for p in p2p_clone.iter() {
                    let is_active =
                        state.chat.chat_active_channel == format!("p2pgroup:{}", p.group_id);
                    // A line of the body text tall and no gap, as a DM row (BUG-243: 24 points
                    // and a 2-point gap, a server header's size, not a conversation's).
                    let hdr_height = super::channel_row::text_row_height(ui, theme);
                    let full_w = ui.available_width();
                    let (row_rect, row_resp) = ui.allocate_exact_size(
                        Vec2::new(full_w, hdr_height),
                        egui::Sense::click(),
                    );
                    let row_resp = row_resp.hint("chat.left_panel.group_row_hint");
                    // Cog (settings) sits at the right edge — opens the group
                    // menu (Copy invite / Leave / Disband). Computed here so both
                    // the paint pass and the interact below share the rect.
                    let cog_rect = egui::Rect::from_center_size(
                        egui::pos2(row_rect.right() - 14.0, row_rect.center().y),
                        Vec2::splat(16.0),
                    );
                    if ui.is_rect_visible(row_rect) {
                        let bump: u8 = if is_active { 40 } else if row_resp.hovered() { 28 } else { 0 };
                        let bg = if bump > 0 {
                            Color32::from_rgba_premultiplied(
                                theme.group_bg().r().saturating_add(bump),
                                theme.group_bg().g().saturating_add(bump),
                                theme.group_bg().b().saturating_add(bump),
                                theme.group_bg().a(),
                            )
                        } else { theme.group_bg() };
                        ui.painter().rect_filled(row_rect, 0.0, bg);
                        let cy = row_rect.center().y;
                        // Crown (gold) marks a group I created/own, just left of
                        // the name. Joined groups have no crown; their name keeps
                        // the default indent. Painted shape — the egui font has
                        // no crown glyph (emoji tofu).
                        let name_x = if p.is_creator {
                            let crown_rect = egui::Rect::from_center_size(
                                egui::pos2(row_rect.left() + 12.0, cy),
                                Vec2::splat(13.0),
                            );
                            // Gold via the theme's `warning` token (an
                            // amber/gold) — keeps the crown themeable, no
                            // hardcoded literal.
                            crate::gui::widgets::icons::paint_crown(
                                ui.painter(),
                                crown_rect,
                                theme.warning(),
                            );
                            row_rect.left() + 24.0
                        } else {
                            row_rect.left() + 12.0
                        };
                        // Group name, its emoji as the pack's pictures.
                        let name_rect = widgets::emoji::text(
                            ui.painter(),
                            egui::pos2(name_x, cy),
                            egui::Align2::LEFT_CENTER,
                            &p.name,
                            egui::FontId::proportional(theme.body_size),
                            if is_active { theme.accent() } else { theme.text_primary() },
                        );
                        // Reports members sent me about it (10j): a count that opens Safety.
                        crate::gui::pages::safety_group_reports::group_count(ui, theme, state, name_rect, &p.group_id);
                        // Member count, right-aligned (left of the cog).
                        ui.painter().text(
                            egui::pos2(row_rect.right() - 28.0, cy),
                            egui::Align2::RIGHT_CENTER,
                            format!("{}", p.members.len()),
                            egui::FontId::proportional(theme.font_size_small),
                            theme.text_muted(),
                        );
                        // Cog icon (accent on hover, matching the legacy groups).
                        let on_cog = cog_rect.contains(
                            ui.ctx().input(|i| i.pointer.hover_pos().unwrap_or_default()),
                        );
                        let cog_color = if on_cog { theme.accent() } else { theme.text_muted() };
                        crate::gui::widgets::icons::paint_cog(
                            ui.painter(),
                            egui::Rect::from_center_size(cog_rect.center(), Vec2::splat(11.0)),
                            cog_color,
                        );
                        if on_cog {
                            let rgb = crate::gui::widgets::row::rgb_from_time(p2p_ctx_time);
                            ui.painter().rect_stroke(
                                cog_rect.shrink(1.0),
                                CornerRadius::same(3),
                                Stroke::new(1.0_f32, rgb),
                                egui::StrokeKind::Outside,
                            );
                            ui.ctx().request_repaint();
                        }
                    }
                    // Cog interact (after row_resp so it wins its sub-rect:
                    // egui's last-interact-wins keeps a cog click from also
                    // opening the group).
                    let cog_resp = ui.interact(
                        cog_rect,
                        ui.scope_id().with("p2pcog").with(&p.group_id),
                        egui::Sense::click(),
                    )
                    .hint("chat.left_panel.group_cog_hint");
                    if cog_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let menu_id = ui.scope_id().with("p2pmenu").with(&p.group_id);
                    // The cog opens the menu under itself. A right-click on the row opens the same menu where
                    // the pointer is (BUG-246): it toggled the cog's menu, which egui closes on any click
                    // outside the cog in that same frame, so it never showed.
                    // A pick closes the menu it is in (egui 0.32: menus and these lists close on a
                    // click); a hold-to-confirm, which no click ends, closes it itself.
                    let mut group_menu = |ui: &mut egui::Ui| {
                        ui.set_min_width(180.0);
                        crate::gui::widgets::emoji::label(ui,
                            RichText::new(&p.name)
                                .size(theme.font_size_body)
                                .color(theme.text_primary())
                                .strong(),
                        );
                        ui.separator();
                        if ui.button(t("chat.left_panel.copy_invite_ticket")).hint("chat.left_panel.copy_invite_ticket_hint").clicked() {
                            p2p_copy_invite = Some((p.group_id.clone(), p.name.clone()));
                        }
                        // 3s hold: a short gate so a stray tap doesn't drop
                        // you from a group; rejoining needs a new invite.
                        if hold_to_confirm_button(
                            ui,
                            theme,
                            egui::Id::unique(("p2p_leave_hold", p.group_id.as_str())),
                            t("chat.left_panel.leave_group"),
                            t("chat.left_panel.leave_group_holding"),
                            3.0,
                            t("chat.left_panel.leave_group_tip"),
                        ) {
                            p2p_leave_gid = Some(p.group_id.clone());
                            ui.close();
                        }
                        // Disband: creator only. Press-and-HOLD (5s): this
                        // destroys the group for EVERY member, irreversibly.
                        if p.is_creator
                            && hold_to_confirm_button(
                                ui,
                                theme,
                                egui::Id::unique(("p2p_disband_hold", p.group_id.as_str())),
                                t("chat.left_panel.disband_group"),
                                t("chat.left_panel.disband_group_holding"),
                                5.0,
                                t("chat.left_panel.disband_group_tip"),
                            )
                        {
                            p2p_disband_gid = Some(p.group_id.clone());
                            ui.close();
                        }
                    };
                    crate::gui::widgets::drop_down::drop_down(&cog_resp, menu_id, false, egui::PopupCloseBehavior::CloseOnClick, |ui| group_menu(ui));
                    row_resp.context_menu(|ui| group_menu(ui));
                    if row_resp.clicked() {
                        super::phone::room_tapped(ui.ctx());
                        open_p2p_id = Some(p.group_id.clone());
                    }
                    if row_resp.hovered() && !cog_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                }
                if let Some(gid) = open_p2p_id {
                    // Switch the active channel INSTANTLY (the header + "Loading…"
                    // render this frame), then load the group on a background
                    // thread — no UI freeze. apply_group_load fills in the
                    // messages when the worker returns.
                    state.chat.chat_active_channel = format!("p2pgroup:{}", gid);
                    state.chat.p2p_group_invite_status.clear();
                    state.chat.chat_reply_to = None;
                    // Drop the previous group's rows immediately so we don't
                    // briefly show stale history under the new header.
                    state.chat.chat_messages.retain(|m| !m.channel.starts_with("p2pgroup:"));
                    spawn_group_load(state, &gid, true);
                }
                // Apply deferred popup actions.
                if let Some((gid, name)) = p2p_copy_invite {
                    mint_and_copy_p2p_invite(ui.ctx(), state, &gid, &name);
                }
                if let Some(gid) = p2p_leave_gid {
                    leave_p2p_group(state, &gid);
                }
                if let Some(gid) = p2p_disband_gid {
                    disband_p2p_group(state, &gid);
                }

                // (Legacy relay-group rendering removed 2026-08-23: the
                // plaintext group system died server-side; groups are the E2EE
                // P2P list above.)
            });
    }
}

// ── Servers Section ──

fn draw_servers_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // NO sorting: the list keeps the user's saved order, stable across
    // switches (operator field test 3: "have them maintain their place
    // when I switch"). Reordering is drag-and-drop on the rows.

    let collapsed = state.chat.chat_servers_collapsed;

    // Build a virtual server from the current connection
    let connected = state.chat.ws_client.as_ref().map_or(false, |c| c.is_connected());

    let virtual_server_count = if connected { 1 } else { 0 } + state.chat.chat_servers.len();

    let header_label = tf("chat.left_panel.servers_section", &[("count", &virtual_server_count)]);

    let mut add_server_clicked = false;
    let mut manage_servers_clicked = false;
    if tinted_section_header_with_buttons(
        ui,
        theme,
        &header_label,
        collapsed,
        theme.server_bg(),
        |ui| {
            let (plus_rect, plus_resp) = crate::gui::widgets::icons::icon_button(ui, 14.0);
            let plus_color = if plus_resp.hovered() { theme.text_strong() } else { theme.text_secondary() };
            crate::gui::widgets::icons::paint_plus(ui.painter(), plus_rect, plus_color);
            if plus_resp.called(t("chat.modals.add_server_title")).hint("chat.left_panel.add_server_hint").clicked() {
                add_server_clicked = true;
            }
            // Manage servers: the whole Server Control Center (health,
            // control, console, config, host-a-node) opens from HERE now --
            // the top-nav "Servers" tab was folded into this header at the
            // operator's request (one servers concept, one place).
            let (srv_rect, srv_resp) = crate::gui::widgets::icons::icon_button(ui, 14.0);
            let srv_color = if srv_resp.hovered() { theme.text_strong() } else { theme.text_secondary() };
            crate::gui::widgets::icons::paint_server(ui.painter(), srv_rect, srv_color);
            if srv_resp
                .called(t("chat.left_panel.manage_servers"))
                .hint("chat.left_panel.manage_servers_hint")
                .clicked()
            {
                manage_servers_clicked = true;
            }
        },
    ) {
        state.chat.chat_servers_collapsed = !state.chat.chat_servers_collapsed;
        state.save_settings();
    }
    if manage_servers_clicked {
        state.go(crate::gui::GuiPage::RelayControl, crate::gui::How::From);
    }
    // (disconnect is handled inside the server name row)
    if add_server_clicked {
        // Fresh form every time: the drafts kept the PREVIOUS entry's
        // URL, so adding a second server opened pre-filled with the
        // first one (report 2026-08-14).
        state.chat.add_server_url_draft.clear();
        state.chat.add_server_name_draft.clear();
        state.chat.show_add_server_modal = true;
        state.chat.add_server_url_draft.clear();
        state.chat.add_server_name_draft.clear();
    }

    if !collapsed {
        Frame::NONE
            .fill(theme.server_bg())
            .inner_margin(egui::Margin::symmetric(0, 1))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                super::protected::draw_hidden_rooms_line(ui, theme, state); // step G, above every server's list
                // Every server renders IN ITS SAVED ORDER: the active one
                // expands in place (draw_active_server_entry below) instead
                // of being pulled out to the top, so the list never
                // reshuffles on switch (operator field test 3). A connected
                // server that is not saved yet still shows, first.
                let current_in_list = {
                    let cur = norm_server_url(&state.servers.server_url);
                    state.chat.chat_servers.iter().any(|s| norm_server_url(&s.url) == cur)
                };
                if connected && !current_in_list {
                    draw_active_server_entry(ui, theme, state);
                    ui.add_space(6.0);
                }

                // Additional saved servers. Clicking a name SWITCHES to that
                // server (points server_url there and reconnects with the same
                // identity) -- the Add Server modal promises this, and before
                // v0.712 the names were plain labels that did nothing.
                let current = state.servers.server_url.trim_end_matches('/').to_string();
                // (url, top_y, bottom_y) of each server's rendered block --
                // the drop targets for drag-reordering.
                let mut row_spans: Vec<(String, f32, f32)> = Vec::new();
                for server in state.chat.chat_servers.clone().iter() {
                    let is_current = server.url.trim_end_matches('/') == current;
                    if is_current && connected {
                        // The active server, rendered IN PLACE at its saved
                        // position (full entry: header, cog, channels, voice).
                        let span_top = ui.cursor().min.y;
                        draw_active_server_entry(ui, theme, state);
                        row_spans.push((server.url.clone(), span_top, ui.cursor().min.y));
                        ui.add_space(6.0);
                        continue;
                    }
                    let span_top = ui.cursor().min.y;
                    // Folded unless the person opened it (servers other than the current one
                    // start folded: the list stays one line a server at dozens of servers).
                    let sec_collapsed = server_folded(state, &server.url, is_current);
                    // This server's VISIBLE channels, computed up front so the
                    // header knows whether to draw a collapse triangle at all.
                    // Bridged rooms live only in COMMONS (field test 4); #local
                    // is an ordinary row like every other room since
                    // 2026-11-02 (docs/design/chat-channels.md section 5).
                    let bg_channels: Vec<crate::gui::ChatChannel> = {
                        // The Commons rooms THIS server is a linked carrier of (chat/commons.rs).
                        let commons = commons_rooms_carried_by(state, &server.url);
                        let listed = |ch: &&crate::gui::ChatChannel| {
                            !(ch.federated && commons.contains(&ch.id)) && crate::engine::protected::lists_channel(state, ch)
                        };
                        if is_current {
                            state.chat.chat_channels.iter().filter(listed).cloned().collect()
                        } else {
                            state
                                .chat.connections
                                .iter()
                                .find(|c| c.url == norm_server_url(&server.url))
                                .map(|c| c.channels.iter().filter(listed).cloned().collect())
                                .unwrap_or_default()
                        }
                    };
                    // Bridged rooms this server carries (federation badge).
                    let bridges: Vec<String> = {
                        let commons = commons_rooms_carried_by(state, &server.url);
                        let pick = |chs: &Vec<crate::gui::ChatChannel>| {
                            chs.iter()
                                .filter(|c| c.federated && commons.contains(&c.id))
                                .map(|c| c.id.clone())
                                .collect::<Vec<String>>()
                        };
                        if is_current {
                            pick(&state.chat.chat_channels)
                        } else {
                            state
                                .chat.connections
                                .iter()
                                .find(|c| c.url == norm_server_url(&server.url))
                                .map(|c| pick(&c.channels))
                                .unwrap_or_default()
                        }
                    };
                    // Live background link state (multi-connection stage 3):
                    // every saved server holds its own connection now, so a
                    // non-current row can still be online, with unread mail.
                    let bg = state
                        .chat.connections
                        .iter()
                        .find(|c| c.url == norm_server_url(&server.url));
                    let bg_online = bg.map_or(false, |c| c.identified);
                    let bg_unread = bg.map_or(false, |c| {
                        c.channels.iter().any(|ch| ch.unread) || c.dms.iter().any(|d| d.unread)
                    });
                    // "All shared": every room this server has is bridged, so
                    // its whole conversation already lives under COMMONS --
                    // say so BEFORE the user clicks in looking for more
                    // (operator field test 3).
                    let bg_all_shared = bg.map_or(false, |c| {
                        c.identified
                            && !c.channels.is_empty()
                            && c.channels.iter().all(|ch| ch.federated)
                    });
                    // NO leading add_space here: the active path has none, and
                    // any asymmetry between the two callers moves a row when
                    // it changes state (field test 7, the 2 px shuffle). The
                    // inter-server gap is the single add_space(6.0) at the
                    // bottom of the loop, identical for both paths.
                    let spec = ServerRowSpec {
                        name: server.name.clone(),
                        url: server.url.clone(),
                        is_current,
                        link_up: bg_online || (is_current && connected),
                        online_count: None,
                        member_count: None,
                        all_shared: bg_all_shared,
                        unread: bg_unread,
                        has_channels: !bg_channels.is_empty(),
                        collapsed: sec_collapsed,
                        bridges,
                        can_forget: !is_current,
                        muted: super::mute_menu::server_mute(state, &server.url),
                    };
                    let out = draw_server_row(ui, theme, state, &spec);
                    // A click on the name folds or opens the list, as the triangle does: the name
                    // is a header, never a hidden way into a room (2026-11-02, docs/design/
                    // chat-channels.md section 5). A room row switches and lands there.
                    if out.collapse_clicked || out.clicked {
                        toggle_server_fold(state, &server.url, is_current);
                    }
                    if out.forget_fired {
                        let rid = server.id.clone();
                        state.chat.chat_servers.retain(|s| s.id != rid);
                        state.save_settings();
                    }
                    if out.cog.clicked() && state.identity.identity_keys.is_some() {
                        // Settings for THIS server: switch (instant when its
                        // background link is live), then open the page. The
                        // switch is the one in gui/connections.rs, shared with
                        // the row below, its rooms and the server strip.
                        if !is_current {
                            state.switch_to_server(&server.url, &server.name);
                        }
                        state.go(crate::gui::GuiPage::ServerSettings, crate::gui::How::From);
                    }
                    // Right-click: Mute server, without switching to it (chat/mute_menu.rs).
                    out.row.context_menu(|ui| {
                        ui.set_min_width(160.0);
                        super::mute_menu::server_items(ui, theme, state, &server.url);
                    });
                    // This server's rooms, live from its background connection
                    // (multi-connection stage 4), drawn by THE room row
                    // (chat/channel_row.rs), the one the server the app is on
                    // draws its rooms with, so a room looks the same whichever
                    // server is active (BUG-242). A room (or its voice mark)
                    // switches to this server and lands in that room. A CURRENT
                    // but offline server (the operator's stopped self-relay)
                    // lists its last-known channels from the legacy fields, so
                    // it never looks channel-less.
                    if !sec_collapsed {
                        for (i, heading) in super::headings::grouped(&bg_channels, |_| true) {
                            let ch = &bg_channels[i];
                            if let Some(heading) = heading {
                                super::headings::draw(ui, theme, &heading);
                            }
                            let out = super::channel_row::draw_room_row(
                                ui,
                                theme,
                                state,
                                &super::channel_row::RoomRowSpec {
                                    id: &ch.id,
                                    name: &ch.name,
                                    server_url: &server.url,
                                    server_name: &server.name,
                                    here: is_current,
                                    open: is_current && ch.id == state.chat.chat_active_channel,
                                    unread: ch.unread,
                                    read_level: ch.read_level,
                                    post_level: ch.post_level,
                                    federated: ch.federated,
                                    voice: ch.voice_enabled.then_some(ch.voice_joined),
                                },
                            );
                            // Mute room and its level (rung 2): a parked server's room has the
                            // active one's right-click, keyed by this server (chat/mute_menu.rs).
                            out.row.context_menu(|ui| {
                                // Copy link: the room's address on ITS server (chat/channel_link.rs).
                                super::channel_link::copy_link_item(ui, state, &server.url, &ch.id);
                                ui.separator();
                                super::mute_menu::room_items(ui, theme, state, &server.url, &ch.id);
                                ui.separator();
                                super::mute_menu::level_items(ui, theme, state, &server.url, &ch.id);
                            });
                            if out.opened {
                                super::phone::room_tapped(ui.ctx());
                            }
                            if (out.opened || out.voice_clicked) && state.identity.identity_keys.is_some() {
                                // The one switch (gui/connections.rs), shared with the cog
                                // and the server strip, then land directly in the room.
                                state.switch_to_server(&server.url, &server.name);
                                // The room the server comes back in keeps what it has
                                // (BUG-035's rule, as on the current server's rows).
                                if state.chat.chat_active_channel != ch.id {
                                    state.chat.chat_active_channel = ch.id.clone();
                                    state.chat.chat_messages.clear();
                                    state.chat.history_fetched = false;
                                }
                                if let Some(c) = state.chat.chat_channels.iter_mut().find(|c| c.id == ch.id) {
                                    c.unread = false;
                                }
                                state.save_settings();
                            }
                        }
                    }
                    row_spans.push((server.url.clone(), span_top, ui.cursor().min.y));
                    // Gap between server sections (operator field test 3):
                    // each server is its own block, visually separated.
                    ui.add_space(6.0);
                }

                // Drag-reorder resolution: while a row is held, draw the
                // insertion line at the nearest slot; on release, move the
                // server there and persist the new order.
                if let Some(drag_url) = state.chat.server_drag.clone() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                    let pointer = ui.input(|i| i.pointer.interact_pos());
                    let released = ui.input(|i| i.pointer.any_released());
                    if let Some(pos) = pointer {
                        let mut insert_at = row_spans.len();
                        for (i, (_, top, bottom)) in row_spans.iter().enumerate() {
                            if pos.y < (top + bottom) * 0.5 {
                                insert_at = i;
                                break;
                            }
                        }
                        let line_y = if insert_at == 0 {
                            row_spans.first().map(|s| s.1)
                        } else {
                            row_spans.get(insert_at - 1).map(|s| s.2)
                        };
                        if let Some(y) = line_y {
                            ui.painter().line_segment(
                                [
                                    egui::pos2(ui.max_rect().min.x, y),
                                    egui::pos2(ui.max_rect().max.x, y),
                                ],
                                egui::Stroke::new(2.0_f32, theme.accent()),
                            );
                        }
                        if released {
                            state.chat.server_drag = None;
                            if let Some(from) =
                                state.chat.chat_servers.iter().position(|s| s.url == drag_url)
                            {
                                let entry = state.chat.chat_servers.remove(from);
                                let mut to = insert_at;
                                if from < insert_at {
                                    to = to.saturating_sub(1);
                                }
                                let to = to.min(state.chat.chat_servers.len());
                                state.chat.chat_servers.insert(to, entry);
                                state.save_settings();
                            }
                        }
                    } else if released {
                        state.chat.server_drag = None;
                    }
                }
            });
    }

    ui.add_space(2.0);
}

// ─────────────────────────────── RIGHT PANEL ──────────────────────────────

/// Whether a server's channel list is folded: what the person chose for it, else folded for every
/// server but the current one (2026-11-02, docs/design/chat-channels.md section 5). Every server
/// lists at least #local now, so at dozens of servers the others start as one line each, and the
/// server you are on shows its rooms.
pub(crate) fn server_folded(state: &GuiState, url: &str, is_current: bool) -> bool {
    state.chat.chat_server_folds.get(&norm_server_url(url)).copied().unwrap_or(!is_current)
}

/// Fold or open a server's channel list (its name or its triangle was clicked), and save.
pub(crate) fn toggle_server_fold(state: &mut GuiState, url: &str, is_current: bool) {
    let folded = server_folded(state, url, is_current);
    state.chat.chat_server_folds.insert(norm_server_url(url), !folded);
    state.save_settings();
}

/// Everything one server header row needs, prepared by the caller.
struct ServerRowSpec {
    name: String,
    /// The row's identity for actions + the identity-color chip.
    url: String,
    is_current: bool,
    link_up: bool,
    /// Active server: online user count shown after the name.
    online_count: Option<usize>,
    /// Active server: total member count at the far right (the X slot,
    /// which the current server doesn't use -- you can't forget it).
    member_count: Option<usize>,
    all_shared: bool,
    unread: bool,
    has_channels: bool,
    collapsed: bool,
    /// Bridged room names this server carries (federation badge + tooltip).
    bridges: Vec<String>,
    /// Offer the hold-to-forget X (saved, non-current rows).
    can_forget: bool,
    /// Muted until (0: until unmuted), for the bell-with-a-slash mark (chat/mute_menu.rs).
    muted: Option<i64>,
}

/// What the row reported back; the caller applies the effects.
struct ServerRowOut {
    /// Left-click anywhere on the row (not on a control).
    clicked: bool,
    collapse_clicked: bool,
    cog: egui::Response,
    forget_fired: bool,
    /// The whole row, for a right-click menu that opens and closes as egui's own (a saved
    /// server's Mute server; the active server's whole menu, BUG-246).
    row: egui::Response,
}

/// THE server header row -- one painter-based template with FIXED slots,
/// used for the active server and every saved server alike, so nothing
/// shifts, resizes, or reorders when the active server changes (operator
/// field tests 3-6; this replaced two divergent implementations).
///
/// Layout, left to right: collapse triangle (or blank), identity color
/// chip, link dot, name (+online count), then right-aligned at fixed
/// offsets: "(current)"/"(all shared)", unread dot, federation badge,
/// cog, drag grip, and the X-or-member-count slot.
fn draw_server_row(
    ui: &mut egui::Ui,
    theme: &Theme,
    state: &mut GuiState,
    spec: &ServerRowSpec,
) -> ServerRowOut {
    const ROW_H: f32 = 24.0;
    let full_w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(full_w, ROW_H), egui::Sense::hover());
    let cy = rect.center().y;
    let row_id = ui.scope_id().with(("srv_row", &spec.url));

    // Background strip: every server reads as its own section.
    let svr_bg = Color32::from_rgba_premultiplied(
        theme.server_bg().r().saturating_add(20),
        theme.server_bg().g().saturating_add(20),
        theme.server_bg().b().saturating_add(20),
        theme.server_bg().a(),
    );
    ui.painter().rect_filled(rect, 0.0, svr_bg);

    // Whole-row interact registered FIRST: egui gives overlapping hits to
    // the LAST-registered widget, so every specific control below (triangle,
    // cog, grip, X) must come after this to win its own region. Getting
    // this backwards is exactly how the cogs went dead in field test 7.
    let row_resp = ui.interact(rect, row_id.with("ctx"), egui::Sense::click()).hint("chat.server_row_hint");
    if row_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // ── Right cluster, fixed offsets from the right edge ──
    let slot_x = rect.right() - 12.0; // X / member count
    let grip_c = egui::pos2(rect.right() - 30.0, cy);
    let cog_c = egui::pos2(rect.right() - 48.0, cy);
    let badge_c = egui::pos2(rect.right() - 65.0, cy);
    let tag_right = rect.right() - 74.0;

    // ── Left slots ──
    let mut cx = rect.left() + 8.0;
    // Collapse triangle (blank keeps alignment when there is nothing to expand).
    let tri_rect = egui::Rect::from_min_size(egui::pos2(cx, cy - 5.0), Vec2::splat(10.0));
    let mut collapse_clicked = false;
    if spec.has_channels {
        if spec.collapsed {
            crate::gui::widgets::icons::paint_triangle_right(ui.painter(), tri_rect, theme.text_secondary());
        } else {
            crate::gui::widgets::icons::paint_triangle_down(ui.painter(), tri_rect, theme.text_secondary());
        }
        // Registered after the row interact, so it wins its region.
        let tri_click = egui::Rect::from_min_size(rect.min, Vec2::new(22.0, ROW_H));
        let tri = ui.interact(tri_click, row_id.with("tri"), egui::Sense::click()).called(crate::gui::widgets::hint::fold_word(spec.collapsed)).hint("chat.server_row_hint");
        if tri.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        collapse_clicked = tri.clicked();
    }
    cx += 14.0;
    // Identity color chip (matches this server's dots on Commons rooms).
    let chip = egui::Rect::from_center_size(egui::pos2(cx + 2.0, cy), egui::vec2(4.0, 14.0));
    ui.painter().rect_filled(chip, 2.0, server_color(&spec.url));
    cx += 10.0;
    // Link dot: green only when genuinely up.
    let dot_color = if spec.link_up { theme.success() } else { theme.text_muted() };
    // Muted: the dot becomes a bell with a slash, in the dot's colour and slot, so the row's
    // online state still shows and the name never moves (chat/mute_menu.rs).
    match spec.muted {
        Some(until) => super::mute_menu::paint_muted_mark(ui, egui::pos2(cx + 4.0, cy), dot_color, row_id.with("muted"), until),
        None => {
            ui.painter().circle_filled(egui::pos2(cx + 4.0, cy), 4.0, dot_color);
        }
    }
    cx += 14.0;
    // Name (+ online count for the active server), RGB-animated when current.
    let name_color = if spec.is_current {
        let t = ui.ctx().input(|i| i.time);
        match theme.nav_active_border_animation {
            crate::gui::theme::anim::RGB_CYCLE => {
                let speed = theme.nav_separator_animation_speed.max(0.0);
                let hue = ((t * 0.3 * speed as f64) % 1.0) as f32;
                crate::gui::pages::escape_menu::hsv_to_rgb(hue.rem_euclid(1.0), 0.9, 1.0)
            }
            crate::gui::theme::anim::PULSE => {
                let speed = theme.nav_separator_animation_speed.max(0.0);
                let p = ((t * 2.0 * speed as f64).sin() * 0.5 + 0.5) as f32;
                let a = theme.accent();
                let b = theme.text_primary();
                Color32::from_rgb( // theme-exempt: animated blend of two theme tokens
                    (a.r() as f32 * p + b.r() as f32 * (1.0 - p)) as u8,
                    (a.g() as f32 * p + b.g() as f32 * (1.0 - p)) as u8,
                    (a.b() as f32 * p + b.b() as f32 * (1.0 - p)) as u8,
                )
            }
            _ => theme.success(),
        }
    } else {
        theme.text_primary()
    };
    let label = match spec.online_count {
        Some(n) => humanity_core::i18n::aside(&spec.name, n),
        None => spec.name.clone(),
    };
    // The name comes first and the tag, right-ALIGNED at tag_right, stands only where the whole name leaves it room (BUG-773:
    // "U..." beside "(current)"). Judged by the widest tag, shown or not, so a name never changes length when "(current)"
    // appears on switch.
    let name_font = egui::FontId::proportional(theme.body_size);
    let tag_reserve = ui
        .fonts_mut(|f| {
            f.layout_no_wrap(
                t("chat.left_panel.tag_all_shared").to_string(),
                egui::FontId::proportional(theme.small_size),
                theme.text_muted(),
            )
        })
        .size()
        .x;
    let max_name_w = (tag_right - cx).max(24.0);
    // Measured as drawn: its emoji as the pack's pictures (widgets/emoji/inline.rs `text`).
    let measure = |ui: &egui::Ui, s: &str| {
        widgets::emoji::layout_singleline(ui.ctx(), s.to_string(), name_font.clone(), name_color)
            .0
            .size()
            .x
    };
    let mut shown = label.clone();
    let tag_fits = measure(ui, &shown) + 8.0 + tag_reserve <= max_name_w;
    if measure(ui, &shown) > max_name_w {
        while !shown.is_empty() && measure(ui, &format!("{}...", shown)) > max_name_w {
            shown.pop();
        }
        shown = format!("{}...", shown.trim_end());
    }
    widgets::emoji::text(
        ui.painter(),
        egui::pos2(cx, cy),
        egui::Align2::LEFT_CENTER,
        &shown,
        name_font.clone(),
        name_color,
    );

    // ── Right cluster contents ──
    // Tag: (current) / (all shared).
    let tag = if spec.is_current {
        Some(t("chat.left_panel.tag_current"))
    } else if spec.all_shared {
        Some(t("chat.left_panel.tag_all_shared"))
    } else {
        None
    };
    if let Some(tag_words) = tag.filter(|_| tag_fits) {
        ui.painter().text(
            egui::pos2(tag_right, cy),
            egui::Align2::RIGHT_CENTER,
            tag_words,
            egui::FontId::proportional(theme.small_size),
            theme.text_muted(),
        );
    }
    // Unread dot.
    if spec.unread && !spec.is_current {
        ui.painter().circle_filled(egui::pos2(badge_c.x + 14.0, cy), 3.0, theme.accent());
    }
    // Federation badge: this server bridges rooms into the Commons.
    if !spec.bridges.is_empty() {
        let br = egui::Rect::from_center_size(badge_c, Vec2::splat(11.0));
        crate::gui::widgets::icons::paint_federation(ui.painter(), br, theme.text_muted());
        let badge_resp = ui.interact(
            br.expand(2.0),
            row_id.with("badge"),
            egui::Sense::hover(),
        );
        badge_resp.on_hover_text(tf(
            "chat.left_panel.bridges_into",
            &[("rooms", &spec.bridges.join(", #"))],
        ));
    }
    // Cog.
    let cog_rect = egui::Rect::from_center_size(cog_c, Vec2::splat(12.0));
    let cog = ui.interact(cog_rect.expand(3.0), row_id.with("cog"), egui::Sense::click()).called(t("nav.server_settings")).hint("chat.left_panel.server_cog_hint");
    let cog_color = if cog.hovered() { theme.accent() } else { theme.text_muted() };
    crate::gui::widgets::icons::paint_cog(ui.painter(), cog_rect, cog_color);
    if cog.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    // Drag grip.
    let grip_rect = egui::Rect::from_center_size(grip_c, Vec2::splat(14.0));
    let grip = ui.interact(grip_rect, row_id.with("grip"), egui::Sense::drag());
    let grip_color = if grip.hovered() || grip.dragged() {
        theme.text_primary()
    } else {
        theme.text_muted()
    };
    for k in 0..3 {
        let y = grip_rect.top() + 4.0 + k as f32 * 3.0;
        ui.painter().line_segment(
            [
                egui::pos2(grip_rect.left() + 2.0, y),
                egui::pos2(grip_rect.right() - 2.0, y),
            ],
            egui::Stroke::new(1.5_f32, grip_color),
        );
    }
    if grip.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    if grip.drag_started() {
        state.chat.server_drag = Some(spec.url.clone());
    }
    grip.hint("chat.left_panel.drag_hint");
    // X (hold to forget) or member count.
    let mut forget_fired = false;
    if spec.can_forget {
        let x_rect = egui::Rect::from_center_size(egui::pos2(slot_x, cy), Vec2::splat(18.0));
        forget_fired = widgets::hold_to_confirm_at( // hint-exempt: its last argument (chat.left_panel.forget_server_tip) is the words it shows on hover
            ui,
            theme,
            row_id.with("forget"),
            "X",
            x_rect,
            3.0,
            t("chat.left_panel.forget_server_tip"),
        );
    } else if let Some(n) = spec.member_count {
        ui.painter().text(
            egui::pos2(rect.right() - theme.item_padding, cy),
            egui::Align2::RIGHT_CENTER,
            &format!("{}", n),
            egui::FontId::proportional(theme.small_size),
            theme.text_muted(),
        );
    }

    ServerRowOut {
        clicked: row_resp.clicked(),
        collapse_clicked,
        cog,
        forget_fired,
        row: row_resp,
    }
}

/// The active server's menu: under its cog on a click, and where the pointer is on a right-click
/// of its row (BUG-246). True when Disconnect was chosen. A pick closes the menu it is in (both
/// close on a click, egui 0.32).
fn active_server_menu(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, svr_name: &str, is_server_admin: bool) -> bool {
    let mut disconnect = false;
    ui.set_min_width(160.0);
    crate::gui::widgets::emoji::label(ui, RichText::new(svr_name).size(theme.font_size_body).color(theme.text_primary()).strong());
    ui.separator();
    // This server's own chat address (chat/channel_link.rs, BUG-245: it was
    // https://united-humanity.us/chat for every server).
    if ui.button(humanity_core::i18n::t("chat.copy_invite_link")).hint("chat.copy_invite_link_hint").clicked() {
        let url = state.servers.server_url.clone();
        super::channel_link::copy_invite_link(ui.ctx(), state, &url);
    }
    if is_server_admin {
        ui.separator();
        if ui.button(t("chat.left_panel.server_settings")).hint("chat.left_panel.server_settings_hint").clicked() {
            // How::From, so Escape returns to Chat.
            state.go(crate::gui::GuiPage::ServerSettings, crate::gui::How::From);
        }
    }
    ui.separator();
    // Mute server (2026-10-30; removed in v0.847 while there was nothing to mute).
    let url = state.servers.server_url.clone();
    super::mute_menu::server_items(ui, theme, state, &url);
    ui.separator();
    if ui.button(RichText::new(t("chat.left_panel.disconnect")).color(theme.danger())).hint("chat.disconnect_server_hint").clicked() {
        disconnect = true;
    }
    disconnect
}

/// The ACTIVE server's full sidebar entry (header + cog + channels +
/// voice rosters). Extracted verbatim from the old virtual-entry block so
/// the servers loop can render it IN PLACE at the server's saved position.
fn draw_active_server_entry(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if !state.chat.ws_client.as_ref().map_or(false, |c| c.is_connected()) {
        return;
    }
                    let (member_count, online_count) = crate::engine::member_rows::counts(state);
                    let svr_hdr_height = 24.0;
                    let svr_full_w = ui.available_width();
                    // Prefer the SAVED name (field test 5: switching to the
                    // self-relay renamed it to its IP because this header
                    // derived the label from the URL instead of the saved
                    // entry the user named).
                    let svr_name = {
                        let cur = norm_server_url(&state.servers.server_url);
                        state
                            .chat.chat_servers
                            .iter()
                            .find(|s| norm_server_url(&s.url) == cur && !s.name.trim().is_empty())
                            .map(|s| s.name.clone())
                            .unwrap_or_else(|| server_display_name(&state.servers.server_url))
                    };
                    // The same fold state as saved rows; the current server starts open.
                    let svr_collapsed = server_folded(state, &state.servers.server_url, true);
                    let commons_set = commons_rooms_carried_by(state, &state.servers.server_url);
                    let bridges: Vec<String> = state
                        .chat.chat_channels
                        .iter()
                        .filter(|c| c.federated && commons_set.contains(&c.id))
                        .map(|c| c.id.clone())
                        .collect();
                    let has_channels = state
                        .chat.chat_channels
                        .iter()
                        .any(|c| !(c.federated && commons_set.contains(&c.id)));
                    let _ = (svr_hdr_height, svr_full_w);
                    let spec = ServerRowSpec {
                        name: svr_name.clone(),
                        url: state.servers.server_url.clone(),
                        is_current: true,
                        link_up: true,
                        online_count: Some(online_count),
                        member_count: Some(member_count),
                        all_shared: false,
                        unread: false,
                        has_channels,
                        collapsed: svr_collapsed,
                        bridges,
                        can_forget: false,
                        muted: super::mute_menu::server_mute(state, &state.servers.server_url),
                    };
                    let out = draw_server_row(ui, theme, state, &spec);
                    let mut svr_disconnect = false;
                    // A click on the name folds or opens the list, as on every server: until
                    // 2026-11-02 it opened #local, a room with no row of its own ("too hard to find
                    // and add a layer of complexity that we don't need", the operator;
                    // docs/design/chat-channels.md section 5).
                    if out.collapse_clicked || out.clicked {
                        let url = state.servers.server_url.clone();
                        toggle_server_fold(state, &url, true);
                    }
                    let cog_resp = out.cog;
                    let menu_id = ui.scope_id().with("svr_menu");
                    // The cog opens the menu under itself. A right-click on the row opens the same
                    // menu where the pointer is (BUG-246): it toggled the cog's menu, which egui
                    // closes on any click outside the cog in that same frame, so it never showed.
                    // A click toggles it (`drop_down`), and so does a right-click on the cog.
                    if cog_resp.secondary_clicked() {
                        egui::Popup::toggle_id(ui.ctx(), menu_id);
                    }
                    let is_server_admin = {
                        let vr = viewer_role(state);
                        crate::net::roles::is_staff_role(&vr) // the owner too (BUG-332)
                    };
                    crate::gui::widgets::drop_down::drop_down(&cog_resp, menu_id, false, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                        svr_disconnect |= active_server_menu(ui, theme, state, &svr_name, is_server_admin);
                    });
                    out.row.context_menu(|ui| {
                        svr_disconnect |= active_server_menu(ui, theme, state, &svr_name, is_server_admin);
                    });

                    if svr_disconnect {
                        // The one Disconnect path (gui/connections.rs), shared with Server
                        // Settings and an erased account (BUG-135).
                        state.disconnect_active();
                    }

                    // Merged channels (only if not collapsed)
                    if !svr_collapsed {
                    let active = state.chat.chat_active_channel.clone();
                    let channels = state.chat.chat_channels.clone();
                    // Rooms that render ONCE in the COMMONS section above are
                    // hidden from every per-server list (federation-ux.md).
                    let commons_names = commons_rooms_carried_by(state, &state.servers.server_url);

                    // Track which channel index had a voice toggle click
                    let mut voice_toggle_idx: Option<(usize, bool)> = None;
                    // (A per-room gear click was tracked here until 2026-11-03: its target was
                    // an empty rect since v0.187 moved channel admin into Server Settings.)
                    // Voice roster (v0.484): a clicked participant (name, public_key)
                    // opens the per-user control modal; local key marks our own row.
                    let mut voice_user_click: Option<(String, String)> = None;
                    let my_voice_key = state.profile.profile_public_key.clone();
                    let my_rank = super::access::rank_of(state, &my_voice_key);

                    // Field test 4: bridged rooms live ONLY in COMMONS and do not
                    // repeat here. #local is an ordinary row since 2026-11-02 (it was
                    // the server's name; docs/design/chat-channels.md section 5); the
                    // list stays short at many servers because the others start folded.
                    let drawn = super::headings::grouped(&channels, |ch| !(ch.federated && commons_names.contains(&ch.id)) && crate::engine::protected::lists_channel(state, ch));
                    for (idx, heading) in drawn {
                        let ch = &channels[idx];
                        if let Some(heading) = heading {
                            super::headings::draw(ui, theme, &heading);
                        }
                        // THE room row (chat/channel_row.rs), the one every other server's
                        // rooms are drawn with too: the same indent, height, marks and
                        // voice column whichever server is active (BUG-242).
                        let url = state.servers.server_url.clone();
                        let out = super::channel_row::draw_room_row(
                            ui,
                            theme,
                            state,
                            &super::channel_row::RoomRowSpec {
                                id: &ch.id,
                                name: &ch.name,
                                server_url: &url,
                                server_name: &svr_name,
                                here: true,
                                open: ch.id == active,
                                unread: ch.unread,
                                read_level: ch.read_level,
                                post_level: ch.post_level,
                                federated: ch.federated,
                                // No mic on a channel I may not read: its voice room is not mine to join.
                                voice: (ch.voice_enabled && ch.read_level.admits(my_rank)).then_some(ch.voice_joined),
                            },
                        );
                        if out.opened {
                            super::phone::room_tapped(ui.ctx());
                        }
                        if out.voice_clicked {
                            voice_toggle_idx = Some((idx, !ch.voice_joined));
                        } else if out.opened && state.chat.chat_active_channel != ch.id {
                            // Only swap channel context when the click actually changes
                            // channels. Re-clicking the active channel used to clear
                            // chat_messages and re-fetch history, which nuked any
                            // local-echoed unsent reply (BUG-035). Now it's a no-op.
                            state.chat.chat_active_channel = ch.id.clone();
                            state.chat.chat_reply_to = None; // a reply stays in its own conversation
                            state.chat.chat_messages.clear();
                            state.chat.history_fetched = false;
                            // Opening the channel clears its unread dot. (v0.718)
                            if let Some(c) = state.chat.chat_channels.iter_mut().find(|c| c.id == ch.id) {
                                c.unread = false;
                            }
                        }
                        // Right-click: Copy link (the room's address on this server, chat/channel_link.rs).
                        out.row.context_menu(|ui| {
                            super::channel_link::copy_link_item(ui, state, &url, &ch.id);
                            // Mute room (2026-10-30, chat/mute_menu.rs).
                            ui.separator();
                            super::mute_menu::room_items(ui, theme, state, &url, &ch.id);
                            // The room's level (rung 2): every line, mentions and replies, nothing.
                            ui.separator();
                            super::mute_menu::level_items(ui, theme, state, &url, &ch.id);
                        });

                        // Voice roster (v0.481): who is currently connected to this
                        // channel's voice, indented under the row. Populated from the
                        // relay's voice_channel_list broadcast (the relay tracks the
                        // authoritative roster; this is purely a display).
                        for (pk, pname) in &ch.voice_participants {
                            let is_me = pk == &my_voice_key;
                            let pw = ui.available_width();
                            let (prect, presp) = ui.allocate_exact_size(
                                // A line of the body text tall (BUG-243: 0.78 of the theme's row
                                // height, shorter than the name it holds).
                                Vec2::new(pw, super::channel_row::text_row_height(ui, theme)),
                                egui::Sense::click(),
                            );
                            let presp = presp.hint("chat.left_panel.voice_person_hint");
                            if presp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if presp.clicked() {
                                let nm = if pname.trim().is_empty() { t("chat.left_panel.voice_unnamed_player").to_string() } else { pname.clone() };
                                voice_user_click = Some((nm, pk.clone()));
                            }
                            if ui.is_rect_visible(prect) {
                                let isz = 10.0;
                                let pcy = prect.center().y;
                                // Under the room's name, past the voice column (chat/channel_row.rs).
                                let pix = prect.left() + super::channel_row::room_indent(theme);
                                // Your own entry is accent + bold so you can tell at a
                                // glance you are in this channel's voice. (v0.484)
                                let col = if is_me { theme.accent() } else { theme.text_secondary() };
                                let irect = egui::Rect::from_min_size(
                                    egui::pos2(pix, pcy - isz * 0.5), Vec2::splat(isz),
                                );
                                crate::gui::widgets::icons::paint_person(ui.painter(), irect, col);
                                let mut dn = if pname.trim().is_empty() {
                                    t("chat.left_panel.voice_unnamed").to_string()
                                } else {
                                    pname.clone()
                                };
                                if is_me {
                                    dn.push_str("  ");
                                    dn.push_str(t("chat.left_panel.voice_you"));
                                }
                                widgets::emoji::text(
                                    ui.painter(),
                                    egui::pos2(pix + isz + 6.0, pcy),
                                    egui::Align2::LEFT_CENTER,
                                    &dn,
                                    egui::FontId::proportional(theme.body_size * 0.9),
                                    col,
                                );
                            }
                        }
                    }

                    // Apply a voice-roster click: open the per-user control modal
                    // (the same modal reached from the member list). (v0.484)
                    if let Some((name, key)) = voice_user_click {
                        super::modals::open_profile(state, &key, &name);
                    }

                    // Apply voice toggle after the loop. The relay tracks voice
                    // rooms by NUMERIC channel id and expects a `voice_room` message
                    // with action join/leave (the old `voice_join` was ignored by
                    // the relay, so native join never registered). Phase C, v0.491.
                    if let Some((idx, joining)) = voice_toggle_idx {
                        // Voice is per-channel (v0.493): the room id IS this text
                        // channel's own id. Join/leave it through chat/voice_room.rs,
                        // which asks the protected setup's PIN before a join (step G).
                        if let Some(id) = channels.get(idx).map(|c| c.id.clone()) {
                            super::set_voice_room(state, &id, joining);
                        }
                    }

                    // (+ Create Channel button removed in v0.187 — channel
                    // creation now lives inside the Server Settings cog so
                    // the sidebar stays clean. Click the cog next to the
                    // server name to manage all channels in one place.)

                    // (The "all rooms shared" hint row was removed in field
                    // test 5, and the trailing add_space in field test 7:
                    // ANYTHING the active body emits that the saved path
                    // does not is a height delta that shuffles rows on
                    // switch. The active entry must emit EXACTLY a 24 px
                    // header + its channel rows, like every other server.)
                    } // end if !svr_collapsed
}

#[cfg(test)]
#[path = "server_row_tests.rs"]
mod server_row_tests;
#[cfg(test)]
mod tests {
    use super::*;

    /// One headless frame (no GPU) of the left panel, as the chat page draws it.
    fn draw_once(state: &mut GuiState) -> egui::FullOutput {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut out = None;
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(320.0, 900.0))),
                ..Default::default()
            };
            out = Some(ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_left_panel(ui, &theme, state)));
            }));
        }
        out.expect("two frames ran")
    }

    /// BUG-160: opening Chat with no server set must not set one. The connect form used to
    /// write the official server into `server_url` while drawing, and the auto-connect
    /// (`GuiState::may_auto_connect`, which needs a server) then dialled it. The form is
    /// reached ("Not connected" is drawn, and the field shows the official server as its
    /// suggestion), so a panel that drew nothing could not pass.
    ///
    /// Seen red 2026-10-05 with the old draw-time default in place: "drawing the connect
    /// form set a server" (left: "https://united-humanity.us", right: "").
    #[test]
    fn drawing_the_connect_form_sets_no_server() {
        let mut state = GuiState::default();
        state.servers.server_url.clear();
        state.chat.connected_server_url.clear();
        let out = draw_once(&mut state);
        assert_eq!(state.servers.server_url, "", "drawing the connect form set a server");
        assert!(!state.may_auto_connect(), "with no server set, nothing dials");
        let shapes = &out.shapes;
        assert!(
            crate::gui::screen_surface::find_text_in_shapes(shapes, "Not connected").is_some(),
            "the connect form was drawn"
        );
        assert!(
            crate::gui::screen_surface::find_text_in_shapes(shapes, OFFICIAL_SERVER).is_some(),
            "the empty field suggests the official server"
        );
    }

    /// The review of BUG-160's first fix, finding B2: with the field empty, Connect dials the
    /// official server, so the note that Connect signs you up again after an erase (BUG-135) is
    /// that server's. It was looked up for the empty field and not shown, and Connect then
    /// signed a new account up there without it. Seen red 2026-10-05 on efe55abad: "the erase
    /// note of the server Connect dials is not shown".
    #[test]
    fn an_empty_field_shows_the_erase_note_of_the_server_connect_dials() {
        let mut state = GuiState::default();
        state.servers.server_url.clear();
        state.profile.profile_public_key = "ab12cd34".to_string();
        let erased = crate::gui::erased_entry("ab12cd34", OFFICIAL_SERVER);
        state.identity.account_erased_on.insert(erased, crate::gui::EraseOutcome::Erased);
        let out = draw_once(&mut state);
        let note = crate::gui::screen_surface::find_text_in_shapes(&out.shapes, crate::gui::erased_connect_note());
        assert!(note.is_some(), "the erase note of the server Connect dials is not shown");
    }
}
