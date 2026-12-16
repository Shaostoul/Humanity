//! The chat page's OVERLAYS: everything drawn ON TOP of the three panels.
//!
//! One cluster because they share a shape, not a subject. Each of these is a
//! whole surface that appears when a `state.show_*` / `*_open` flag is set,
//! takes over the pointer, does one job, and closes itself; none of them is
//! part of the rail-centre-rail layout, and `draw` calls them in a single block
//! after the panels are painted. Keeping them together is what makes that block
//! readable as "and then, the overlays".
//!
//! Extracted VERBATIM from `gui/pages/chat.rs` (file-size ratchet), which stood
//! at 9,053 lines against an 8,000 budget. Fourth and last of the clusters out
//! in that pass. The only delta beyond the move is seven `pub(super)` prefixes,
//! each commented where it is declared, on overlays whose callers stayed behind.
//!
//! WHAT IS IN HERE:
//!
//!   * `draw_pins_modal` - reading the channel: what is pinned. (Finding an old
//!     message moved to `search_dialog.rs`, 2026-12-08.)
//!   * `draw_user_modal` and its `send_mod_action` - one person: their profile,
//!     the follow control, and the moderation and admin buttons. The action
//!     helper is here because it exists only to give those six buttons one
//!     well-formed `mod_action` message instead of six copies of the JSON.
//!   * `draw_add_server_modal`, `draw_edit_channel_modal` - changing where you
//!     are connected and what a channel is called.
//!   * `draw_create_group_modal`, `draw_join_group_modal` - the two ways into a
//!     P2P group. The work they trigger lives in `p2p_groups.rs`; these are the
//!     forms.
//!   * `draw_commons_info_modal` - the "what is the Commons?" explainer, opened
//!     from the ? on the Commons header. Inline-first: the explanation lives on
//!     the thing it explains.
//!   * `draw_help_modal` - the slash-command reference.
//!   * `draw_incoming_call_modal` and `draw_call_bar` - the voice call, ringing
//!     and then in progress. The bar is not a modal but it is an overlay by the
//!     same rule: `draw` paints it over the panels, and lib.rs paints it over
//!     the world so a call stays visible outside this page.
//!
//! Takes `use super::*` like the page's other children, so the dialog widget,
//! the timestamp helpers, `refresh_p2p_groups` and the page's imports all
//! arrive without any of them being widened.

use super::*;
use crate::gui::layers;
use humanity_core::i18n::{t, t_marked, tf, tn};
use crate::gui::widgets::window_fit::Fitted as _; // every window fits a phone (2026-11-23)

// `pub(super)` only because its caller (`draw`, the page frame) stayed in
// `chat.rs`; it was private when the two lived in one file.
pub(super) fn draw_pins_modal(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let mut open = state.chat.chat_pins_open;
    let channel = state.chat.chat_active_channel.clone();
    let title = tf("chat.modals.pins_title", &[("channel", &channel)]);
    widgets::dialog(ctx, theme, "chat_pins_dialog", &title, &mut open, |ui| {
        ui.set_min_width(520.0);

        // Snapshot the pin list to avoid borrow conflict if rendering triggers
        // state mutations (e.g. clicking a pin to jump to the message).
        let pins = state.chat.chat_pins.get(&channel).cloned().unwrap_or_default();
        if pins.is_empty() {
            ui.label(
                RichText::new(t("chat.modals.pins_none"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            return;
        }

        ui.label(
            RichText::new(tn("chat.modals.pins_count", pins.len() as i64, &[]))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        ui.add_space(theme.spacing_sm);

        // Mods/admins get a per-pin Unpin button (v0.722 commands-to-buttons
        // pass — /unpin <N> previously had no clickable path).
        let can_unpin = {
            let vr = viewer_role(state);
            crate::net::roles::is_staff_role(&vr) // the owner too (BUG-332)
        };
        let mut unpin_index: Option<usize> = None;
        ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
            for (pi, p) in pins.iter().enumerate() {
                widgets::card(ui, theme, |ui| {
                    ui.horizontal(|ui| {
                        crate::gui::widgets::emoji::label(ui,
                            RichText::new(&p.from_name)
                                .size(theme.font_size_body)
                                .color(theme.text_primary())
                                .strong(),
                        );
                        ui.label(
                            RichText::new(format_timestamp(p.original_timestamp))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if can_unpin {
                                if widgets::Button::ghost(t("chat.modals.unpin")).hint("chat.modals.unpin_hint").show(ui, theme) {
                                    // The relay's /unpin is 1-based.
                                    unpin_index = Some(pi + 1);
                                }
                            }
                            ui.label(
                                RichText::new(tf("chat.modals.pinned_by", &[("name", &p.pinned_by)]))
                                    .size(theme.font_size_small)
                                    .color(theme.text_muted()),
                            );
                        });
                    });
                    ui.label(
                        RichText::new(&p.content)
                            .size(theme.font_size_small)
                            .color(theme.text_secondary()),
                    );
                });
                ui.add_space(theme.spacing_xs);
            }
        });
        if let Some(n) = unpin_index {
            send_slash_command(state, &format!("/unpin {}", n));
        }
    });
    if !open {
        state.chat.chat_pins_open = false;
    }
}

// ─────────────────────────────── User Profile Modal ────────────────────────

/// Open the profile card for `key`, shown as `name` (what the opener drew; may be empty), setting
/// all three together so the card never keeps the last person's name (BUG-244: a DM row's View
/// Profile set only the key). The two openers inside the message list (chat.rs: a mention, a
/// line's name) set the same three fields by hand, since the list holds a borrow of `state`.
pub(crate) fn open_profile(state: &mut GuiState, key: &str, name: &str) {
    state.chat.chat_user_modal_open = true;
    state.chat.chat_user_modal_key = key.to_string();
    state.chat.chat_user_modal_name = name.trim().to_string();
    // Their links and "I'm live" (2026-11-29): asked for as the card opens, with their friendship
    // pass when held, so the card shows what they let this app see (pages/profile_links.rs).
    let shown = card_name(state);
    crate::gui::pages::profile_links::ask_for(state, key, &shown);
}

/// The name the card shows: the opener's, else found from the key (the member list, friends, the
/// DM list, then the start of the key), never blank (BUG-244, the operator's "?" card).
pub(crate) fn card_name(state: &GuiState) -> String {
    let given = state.chat.chat_user_modal_name.trim();
    if !given.is_empty() {
        return given.to_string();
    }
    crate::engine::dm::dm_display_name(state, &state.chat.chat_user_modal_key)
}

pub(crate) fn draw_user_modal(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if !state.chat.chat_user_modal_open { return; }

    let name = card_name(state);
    let key = state.chat.chat_user_modal_key.clone();

    // ── Derive everything read-only up front (one borrow of state), so the
    // dialog closure only needs state for the action mutations. ──
    let user_entry = state.chat.chat_users.iter().find(|u| u.public_key == key);
    let user_role = user_entry.map(|u| u.role.clone()).unwrap_or_default();
    let user_status = user_entry.map(|u| u.status.clone()).unwrap_or_else(|| "offline".to_string());
    // Empty status but present in the roster ⇒ treat as online.
    let effective_status = if user_status.is_empty() { "online".to_string() } else { user_status };
    // They said "I'm live" in their links (the member list's time, or their card's answer).
    let live = crate::gui::pages::profile_links::live_now(state, &key, crate::gui::pages::profile_links::now_ms());

    // Relationship (both directions, v0.721 — mirrors the web profile's
    // Friends / Following / Follows you).
    let is_following = state.chat.chat_following_keys.contains(&key)
        || state.chat.chat_friends.iter().any(|f| f.public_key == key);
    let follows_me = state.chat.chat_followers.contains(&key);

    // Voice call (v0.705). Disabled when we're already in any call state or
    // calling ourselves; the ring goes out and the callee (web or native)
    // sees the incoming-call prompt.
    let can_call = super::call_gate::may_ring(state, &key);

    let my_role = viewer_role(state);
    let is_mod = crate::net::roles::is_staff_role(&my_role); // the owner too (BUG-332)
    let is_admin = crate::net::roles::is_admin_role(&my_role);
    let roles = state.chat.chat_roles.clone();

    let mut open = true;
    let mut close_after = false;

    // Scrolling: its height depends on what is chosen in "Your settings for <name>" and on the
    // viewer's role, so its end (Close) is never cut off on a short window.
    widgets::dialog_scrolling(ctx, theme, "user_profile_dialog", t("chat.modals.profile_title"), &mut open, |ui| {
        ui.set_min_width(320.0);

        // ── Identity header (avatar, name, status), all centered ──
        ui.vertical_centered(|ui| {
            // Avatar: filled disc in the name's hash color, wrapped in a soft
            // ring of the same hue so it reads as an intentional badge.
            let icon_color = name_color(&name);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(80.0), egui::Sense::hover());
            ui.painter().circle_filled(rect.center(), 38.0, icon_color.gamma_multiply(0.30));
            ui.painter().circle_filled(rect.center(), 32.0, icon_color);
            let initial = name.chars().next().unwrap_or('?').to_uppercase().to_string();
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                &initial,
                egui::FontId::proportional(32.0),
                Color32::WHITE,
            );

            ui.add_space(theme.spacing_sm);

            // Name + role badge
            ui.horizontal(|ui| {
                crate::gui::widgets::emoji::label(ui,
                    RichText::new(&name)
                        .size(theme.font_size_heading)
                        .color(theme.text_primary())
                        .strong(),
                );
                if !user_role.is_empty() && user_role != "member" {
                    draw_role_badges(ui, theme, &user_role, &roles);
                }
            });

            ui.add_space(4.0);

            // Status dot + label. "Streaming live now" when they said "I'm live" in their links
            // (2026-11-29, pages/profile_links.rs); the relay never sent the "streaming" status
            // the old arm here waited for.
            let (dot_color, status_text) = match effective_status.as_str() {
                _ if live => (theme.danger(), humanity_core::i18n::t("profile_links.live_now")),
                "offline" => (theme.text_muted(), t("chat.modals.status_offline")),
                "away" => (theme.warning(), t("chat.modals.status_away")),
                "busy" | "dnd" => (theme.danger(), t("chat.modals.status_dnd")),
                _ => (theme.success(), t("chat.modals.status_online")),
            };
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                ui.painter().circle_filled(dot.center(), 4.0, dot_color);
                ui.label(
                    RichText::new(status_text)
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
            });

            // Relationship line (plain words — U+2190 "←" is tofu in the app font).
            let relationship = match (is_following, follows_me) {
                (true, true) => Some((t("chat.people.friends"), theme.success())),
                (true, false) => Some((t("chat.people.you_follow"), theme.text_secondary())),
                (false, true) => Some((t("chat.people.follows_you"), theme.warning())),
                (false, false) => None,
            };
            if let Some((txt, color)) = relationship {
                ui.add_space(2.0);
                ui.label(RichText::new(txt).size(theme.font_size_small).color(color));
            }
        });

        ui.add_space(theme.spacing_md);

        // ── Public key, in a subtle framed row with an inline Copy ──
        let display_key = if key.len() > 16 {
            format!("{}...{}", humanity_core::text::prefix(&key, 8), humanity_core::text::suffix(&key, 8))
        } else {
            key.clone()
        };
        Frame::NONE
            .fill(theme.bg_secondary())
            .corner_radius(CornerRadius::same(theme.border_radius as u8))
            .inner_margin(theme.spacing_sm)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(t("chat.modals.key"))
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                    ui.add_space(6.0);
                    // Monospace: a member key is compared character by
                    // character against another screen.
                    ui.label(
                        RichText::new(&display_key)
                            .monospace()
                            .size(theme.font_size_small)
                            .color(theme.text_secondary()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::Button::ghost(t("common.copy")).hint("chat.modals.copy_key_hint").show(ui, theme) {
                            ui.ctx().copy_text(key.clone());
                        }
                    });
                });
            });

        // Their links, and Watch on <site> while they are live (2026-11-29, pages/profile_links.rs).
        crate::gui::pages::profile_links::draw_viewed(ui, theme, state, &key);

        ui.add_space(theme.spacing_md);

        // ── Primary actions ──
        // Send DM — the most common action, full width.
        if widgets::Button::primary(t("chat.modals.send_dm")).full_width().hint("chat.modals.send_dm_hint").show(ui, theme) {
            let dm_channel = format!("dm:{}", key);
            if !state.chat.chat_dms.iter().any(|d| d.user_key == key) {
                state.chat.chat_dms.push(crate::gui::ChatDm {
                    user_name: name.clone(),
                    user_key: key.clone(),
                    last_message: String::new(),
                    timestamp: String::new(),
                    unread: false,
                });
            }
            if state.chat.chat_active_channel != dm_channel {
                // Local-store open (sealed-sender: no server history call).
                open_dm_conversation(state, &key);
            }
            close_after = true;
        }

        ui.add_space(theme.spacing_sm);

        // Call + Follow/Unfollow, equal width side by side.
        ui.columns(2, |cols| {
            // Voice call
            if widgets::Button::secondary(t("chat.phone.call"))
                .disabled(!can_call)
                .full_width()
                .hint(if can_call { "chat.phone.call_hint" } else { "chat.phone.call_busy_hint" })
                .show(&mut cols[0], theme)
            {
                // Through the call gate (chat/call_gate.rs): a device that cannot carry the call says so.
                super::call_gate::call_pressed(state, &key, &name);
                close_after = true;
            }

            // Unfollow, Follow back, or Add: a stranger's one tap sends the contact request (people/card_actions.rs).
            super::people::card_actions::draw_follow(&mut cols[1], theme, state, &key);
        });
        super::people::card_actions::draw_note(ui, theme, state, &key, &name); // what Add came to
        super::reach::draw_refusal_notice(ui, theme, state, &key); // their gate refused us (step B)
        super::people::card_actions::draw_invite(ui, theme, state, &key, &name); // a friend: to a group or room
        super::person_controls::draw(ui, theme, state, &key, &name); // Your settings for <name>
        super::report_dialog::draw_profile_report(ui, theme, state, &key); // Report (step D)
        super::blocking::draw_profile_block(ui, theme, state, &key); // Block / Unblock (step C)

        // (The dead "Watch Stream" button, v0.845, is Watch on <site> above since 2026-11-29.)

        // ── Moderation (mods + admins) ──
        if is_mod {
            ui.add_space(theme.spacing_md);
            ui.separator();
            ui.add_space(theme.spacing_sm);
            ui.label(
                RichText::new(t("chat.modals.moderation"))
                    .size(theme.font_size_small)
                    .color(theme.warning())
                    .strong(),
            );
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                if widgets::Button::secondary(t("chat.modals.mute")).full_width().hint("chat.modals.mute_hint").show(&mut cols[0], theme) {
                    send_mod_action(state, "mute", &key, &name);
                }
                if widgets::Button::secondary(t("chat.modals.kick")).full_width().hint("chat.modals.kick_hint").show(&mut cols[1], theme) {
                    send_mod_action(state, "kick", &key, &name);
                }
            });
        }

        // ── Admin ──
        if is_admin {
            ui.add_space(theme.spacing_sm);
            ui.label(
                RichText::new(t("chat.modals.admin"))
                    .size(theme.font_size_small)
                    .color(theme.danger())
                    .strong(),
            );
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                if widgets::Button::danger(t("chat.modals.ban")).full_width().hint("chat.modals.ban_hint").show(&mut cols[0], theme) {
                    send_mod_action(state, "ban", &key, &name);
                }
                let target_is_mod = user_role == "moderator" || user_role == "mod";
                let mod_btn_label = if target_is_mod { t("chat.modals.unmod") } else { t("chat.modals.mod") };
                let mod_hint = if target_is_mod { "chat.modals.unmod_hint" } else { "chat.modals.mod_hint" };
                if widgets::Button::secondary(mod_btn_label).full_width().hint(mod_hint).show(&mut cols[1], theme) {
                    send_mod_action(state, if target_is_mod { "unmod" } else { "mod" }, &key, &name);
                }
            });

            // Verify quick action (v0.687). Only plain members can be verified
            // (the relay refuses elevated targets — v0.692 an unguarded click
            // silently demoted mods/admins via role overwrite).
            let target_is_verified = user_role == "verified";
            let verify_applicable = target_is_verified
                || matches!(user_role.as_str(), "" | "member" | "user" | "unverified");
            if verify_applicable {
                ui.add_space(4.0);
                let verify_label = if target_is_verified { t("chat.modals.unverify") } else { t("chat.modals.verify") };
                let verify_hint = if target_is_verified { "chat.modals.unverify_hint" } else { "chat.modals.verify_hint" };
                if widgets::Button::secondary(verify_label).full_width().hint(verify_hint).show(ui, theme) {
                    send_mod_action(state, if target_is_verified { "unverify" } else { "verify" }, &key, &name);
                }
            }

            // ── Role assignment dropdown (roles Phase R2) ──
            // Lists every role from the relay's role_list; picking one sends
            // set_user_role. The operator's chosen path for custom roles (e.g.
            // give dad a "Family" role with can_stream). Mod/Unmod stay as
            // quick shortcuts above.
            if !roles.is_empty() {
                ui.add_space(theme.spacing_sm);
                let current_label = roles
                    .iter()
                    .find(|r| r.id == user_role)
                    .map(|r| r.label.clone())
                    .unwrap_or_else(|| {
                        if user_role.is_empty() { t("chat.modals.role_unverified").to_string() } else { user_role.clone() }
                    });
                let mut picked: Option<String> = None;
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(t("chat.modals.role"))
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                    egui::ComboBox::from_id_salt(("user_role_combo", key.as_str()))
                        .selected_text(current_label)
                        .show_ui(ui, |ui| {
                            for r in &roles {
                                // Each label in its own badge color so custom
                                // roles read distinctly; selectable_label's
                                // highlight marks the current selection (no
                                // glyph needed — keeps icon_glyph_lint happy).
                                let sel = r.id == user_role;
                                if ui.selectable_label(
                                    sel,
                                    RichText::new(&r.label).color(parse_role_color(&r.color, theme)),
                                ).hint("chat.modals.role_pick_hint").clicked() {
                                    picked = Some(r.id.clone());
                                }
                            }
                        })
                        .response
                        .hint("chat.modals.role_hint");
                });
                if let Some(rid) = picked {
                    if rid != user_role {
                        if let Some(ref client) = state.chat.ws_client {
                            if client.is_connected() {
                                let msg = serde_json::json!({
                                    "type": "set_user_role",
                                    "target": key,
                                    "role_id": rid,
                                });
                                client.send(&msg.to_string());
                            }
                        }
                    }
                }
            }
        }

        ui.add_space(theme.spacing_md);
        if widgets::Button::ghost(t("common.close")).full_width().hint("chat.modals.profile_close_hint").show(ui, theme) {
            close_after = true;
        }
    });

    if !open || close_after {
        state.chat.chat_user_modal_open = false;
    }
}

/// Send a `mod_action` WS message (mute/kick/ban/mod/unmod/verify/unverify).
/// Extracted so the moderation + admin buttons in the user modal share one
/// well-formed message shape instead of copy-pasting the JSON six times.
fn send_mod_action(state: &GuiState, action: &str, target_key: &str, target_name: &str) {
    if let Some(ref client) = state.chat.ws_client {
        if client.is_connected() {
            let msg = serde_json::json!({
                "type": "mod_action",
                "action": action,
                "target": target_key,
                "target_name": target_name,
            });
            client.send(&msg.to_string());
        }
    }
}


// ─────────────────────────────── Add Server Modal ───────────────────────

// `pub(super)` only because its caller (`draw`, the page frame) stayed in
// `chat.rs`.
pub(super) fn draw_add_server_modal(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let mut open = state.chat.show_add_server_modal;
    widgets::dialog(ctx, theme, "add_server_dialog", t("chat.modals.add_server_title"), &mut open, |ui| {
        ui.set_min_width(380.0);
        widgets::glossary_words(ui, theme, t_marked("chat.modals.add_server_intro"), theme.font_size_small, theme.text_muted());
        ui.add_space(theme.spacing_md);

        widgets::form_row(ui, theme, t("chat.modals.server_url"), |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut state.chat.add_server_url_draft)
                    .desired_width(280.0)
                    .hint_text("https://example.com"),
            )
            .hint("chat.modals.server_url_hint");
        });
        widgets::form_row(ui, theme, t("chat.modals.display_name"), |ui| {
            widgets::emoji::text_box::show(
                egui::TextEdit::singleline(&mut state.chat.add_server_name_draft)
                    .desired_width(280.0)
                    .hint_text(t("chat.modals.display_name_placeholder"))
                    .layouter(&mut widgets::emoji::text_box::one_line),
                ui,
            )
            .response
            .response
            .hint("chat.modals.display_name_hint");
        });

        ui.add_space(theme.spacing_md);

        // Validation: URL must be non-empty and parse-able with http/https
        // scheme. Doesn't reach the server here — the connect attempt
        // happens later when the user clicks the new server's row.
        // Be forgiving: if the user typed a bare host with no scheme (e.g.
        // "server1.example.com"), assume https:// so the Add button doesn't
        // just grey out with no explanation. (v0.714)
        let raw = state.chat.add_server_url_draft.trim();
        let url_owned = if !raw.is_empty()
            && !raw.starts_with("http://")
            && !raw.starts_with("https://")
            && raw.contains('.')
            && !raw.contains(' ')
        {
            format!("https://{raw}")
        } else {
            raw.to_string()
        };
        let url = url_owned.as_str();
        let url_valid = !url.is_empty()
            && (url.starts_with("https://") || url.starts_with("http://"))
            && url.len() > 8;

        ui.horizontal(|ui| {
            ui.add_enabled_ui(url_valid, |ui| {
                if widgets::Button::primary(t("chat.modals.add")).hint("chat.modals.add_server_hint").show(ui, theme) {
                    let normalized = url.trim_end_matches('/').to_string();
                    let derived_name = normalized
                        .trim_start_matches("https://")
                        .trim_start_matches("http://")
                        .split('/').next().unwrap_or("server").to_string();
                    let display_name = if state.chat.add_server_name_draft.trim().is_empty() {
                        derived_name
                    } else {
                        state.chat.add_server_name_draft.trim().to_string()
                    };
                    // Append to chat_servers if not already present.
                    if !state.chat.chat_servers.iter().any(|s| s.url == normalized) {
                        state.chat.chat_servers.push(crate::gui::ChatServer {
                            id: format!("srv_{}", normalized),
                            name: display_name,
                            url: normalized,
                            connected: false,
                            channels: Vec::new(),
                            voice_channels: Vec::new(),
                        });
                        // Persist: saved servers used to vanish on relaunch
                        // because nothing wrote them to AppConfig (2026-08-14).
                        state.prefs.settings_dirty = true;
                    }
                    state.chat.show_add_server_modal = false;
                }
            });
            ui.add_space(theme.spacing_sm);
            if widgets::Button::secondary(t("common.cancel")).hint("chat.modals.add_server_cancel_hint").show(ui, theme) {
                state.chat.show_add_server_modal = false;
            }
        });
    });
    if !open {
        state.chat.show_add_server_modal = false;
    }
}

// ─────────────────────────────── Edit Channel Modal ──────────────────────

// `pub(super)` only because its caller (`draw`, the page frame) stayed in
// `chat.rs`.
pub(super) fn draw_edit_channel_modal(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let mut open = state.chat.show_channel_edit_modal;
    widgets::dialog(ctx, theme, "edit_channel_dialog", t("chat.modals.edit_channel_title"), &mut open, |ui| {
        ui.set_min_width(300.0);

        ui.label(
            RichText::new(tf("chat.modals.editing", &[("channel", &state.chat.edit_channel_id)]))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        ui.add_space(theme.spacing_sm);

        widgets::form_row(ui, theme, t("chat.modals.channel_name"), |ui| {
            widgets::emoji::text_box::show(egui::TextEdit::singleline(&mut state.chat.edit_channel_name).desired_width(220.0).layouter(&mut widgets::emoji::text_box::one_line), ui)
                .response
                .response
                .hint("chat.modals.channel_name_hint");
        });
        widgets::form_row(ui, theme, t("chat.modals.description"), |ui| {
            widgets::emoji::text_box::show(egui::TextEdit::singleline(&mut state.chat.edit_channel_description).desired_width(220.0).layouter(&mut widgets::emoji::text_box::one_line), ui)
                .response
                .response
                .hint("chat.modals.description_hint");
        });

        // Channel flag toggles. These mutate the local ChatChannel for instant
        // feedback; the Save button persists them to the relay below. Read the
        // current values out of chat_channels (the modal's source of truth).
        let (mut voice_enabled, mut read_level, mut post_level) = state.chat.chat_channels.iter()
            .find(|c| c.id == state.chat.edit_channel_id)
            .map(|c| (c.voice_enabled, c.read_level, c.post_level))
            .unwrap_or_default();
        if ui.checkbox(&mut voice_enabled, t("chat.modals.voice_enabled")).hint("chat.modals.voice_enabled_hint").changed() {
            if let Some(ch) = state.chat.chat_channels.iter_mut().find(|c| c.id == state.chat.edit_channel_id) {
                ch.voice_enabled = voice_enabled;
            }
        }
        // Who can read and who can post (chat/access.rs, the same pickers as Server Settings).
        let salt = state.chat.edit_channel_id.clone();
        widgets::form_row(ui, theme, humanity_core::i18n::t("chat.level_read_label"), |ui| {
            super::access::read_picker(ui, &salt, 200.0, &mut read_level);
        });
        widgets::form_row(ui, theme, humanity_core::i18n::t("chat.level_post_label"), |ui| {
            super::access::post_picker(ui, &salt, 200.0, &mut post_level);
        });
        if let Some(ch) = state.chat.chat_channels.iter_mut().find(|c| c.id == state.chat.edit_channel_id) {
            ch.read_level = read_level;
            ch.post_level = post_level;
        }

        ui.add_space(theme.spacing_md);

        ui.horizontal(|ui| {
            let name_valid = !state.chat.edit_channel_name.trim().is_empty();
            ui.add_enabled_ui(name_valid, |ui| {
                if widgets::Button::primary(t("common.save")).hint("chat.modals.channel_save_hint").show(ui, theme) {
                    let fields = [state.chat.edit_channel_name.clone(), state.chat.edit_channel_description.clone()];
                    if crate::engine::warnings::guard_stops(state, &[&fields[0], &fields[1]]) {
                        return; // step F's guard: nothing is sent, and the editor stays open
                    }
                    if let Some(ref client) = state.chat.ws_client {
                        if client.is_connected() {
                            // `channel_update` — NOT the old `channel_edit`, which
                            // the relay never had a handler for (so name, desc AND
                            // the flag toggles were all silently dropped). The
                            // relay's channel_update handler is admin-gated, applies
                            // each provided field, and rebroadcasts channel_list;
                            // omitted fields (e.g. federated) are left unchanged.
                            // Mirrors server_settings.rs's Channels-page Save.
                            let msg = serde_json::json!({
                                "type": "channel_update",
                                "channel_id": state.chat.edit_channel_id,
                                "name": state.chat.edit_channel_name.trim(),
                                "description": state.chat.edit_channel_description.trim(),
                                "read_level": read_level.as_str(),
                                "post_level": post_level.as_str(),
                                "voice_enabled": voice_enabled,
                            });
                            client.send(&msg.to_string());
                            log::info!("Channel update: {} (read={}, post={}, voice_enabled={voice_enabled})", state.chat.edit_channel_id, read_level.as_str(), post_level.as_str());
                        }
                    }
                    state.chat.show_channel_edit_modal = false;
                }
            });
            ui.add_space(theme.spacing_sm);
            if widgets::Button::secondary(t("common.cancel")).hint("chat.modals.channel_cancel_hint").show(ui, theme) {
                state.chat.show_channel_edit_modal = false;
            }
        });

        ui.add_space(theme.spacing_md);
        ui.separator();
        ui.add_space(theme.spacing_sm);

        // Delete channel section
        if !state.chat.edit_channel_confirm_delete {
            if widgets::Button::danger(t("chat.modals.delete_channel")).hint("chat.modals.delete_channel_hint").show(ui, theme) {
                state.chat.edit_channel_confirm_delete = true;
            }
        } else {
            widgets::alert(ui, theme, widgets::AlertKind::Warning,
                t("chat.modals.delete_channel_sure"));
            ui.add_space(theme.spacing_sm);
            ui.horizontal(|ui| {
                if widgets::Button::danger(t("chat.modals.delete_yes")).hint("chat.modals.delete_yes_hint").show(ui, theme) {
                    let ch_id = state.chat.edit_channel_id.clone();
                    let ch_name = state.chat.edit_channel_name.clone();
                    send_slash_command(state, &format!("/channel-delete {}", ch_id));
                    if ch_name.to_lowercase() != ch_id.to_lowercase() {
                        send_slash_command(state, &format!("/channel-delete {}", ch_name));
                    }
                    log::info!("Channel delete: id={}, name={}", ch_id, ch_name);
                    if state.chat.chat_active_channel == ch_name {
                        state.chat.chat_active_channel = humanity_protocol::chat_access::MAIN_CHANNEL.to_string();
                    }
                    state.chat.show_channel_edit_modal = false;
                    state.chat.edit_channel_confirm_delete = false;
                }
                ui.add_space(theme.spacing_sm);
                if widgets::Button::secondary(t("chat.modals.delete_no")).hint("chat.modals.delete_no_hint").show(ui, theme) {
                    state.chat.edit_channel_confirm_delete = false;
                }
            });
        }
    });
    if !open {
        state.chat.show_channel_edit_modal = false;
    }
}

// ─────────────────────────────── Create Group Modal ─────────────────────

/// The Create Group dialog's Create: start a P2P group named `new_group_name` with its first
/// invite ticket. With the protected setup on it needs the PIN (a group is a way in that no
/// friend list covers, and the routes line says starting one needs the PIN), and the PIN prompt's
/// right answer runs it again (engine/protected.rs `perform`); the dialog stays open meanwhile.
pub(crate) fn create_p2p_group(state: &mut GuiState) {
    let group_name = state.chat.new_group_name.trim().to_string();
    if group_name.is_empty() {
        return;
    }
    if crate::engine::warnings::holds_own_phrase(state, &[&group_name]) {
        state.chat.create_group_status = crate::net::warnings::guard_line().to_string(); // step F's guard
        return;
    }
    if !crate::engine::protected::allows(state, crate::net::protected::ProtectedAction::StartGroup) {
        return;
    }
    // P2P signed-object create: build group_v1 + an initial 7-day
    // creator-signed invite_v1, all via POST /api/v2/objects.
    // Replaces the legacy WS group_create path (which never
    // produced a working invite URL).
    let server_url = state.servers.server_url.clone();
    let name = group_name;
    let keys = state.identity.identity_keys.clone();
    match keys {
        Some(seed) => {
            match crate::net::api_v2::create_group_and_first_invite(&server_url, &seed, &name, state.chat.new_group_share_history) {
                Ok((group_id, ticket)) => {
                    state.chat.create_group_ticket = Some(ticket);
                    state.chat.create_group_status.clear();
                    log::info!("P2P group created ({}), first invite minted", group_id);
                    humanity_core::debug::push_debug(format!("P2P group create: {} ({})", name, group_id));
                    // Refresh the projection cache so the new group
                    // appears in the left panel when the modal closes.
                    refresh_p2p_groups(state);
                    // Auto-switch into the new group so the creator
                    // lands in it immediately and its epoch key is
                    // live right away (the keygen happens on create;
                    // entering also runs the rekey path). The ticket
                    // modal stays open over it for copying.
                    state.chat.chat_active_channel = format!("p2pgroup:{}", group_id);
                    state.chat.chat_messages.retain(|m| !m.channel.starts_with("p2pgroup:"));
                    spawn_group_load(state, &group_id, true);
                }
                Err(e) => {
                    state.chat.create_group_status = tf("chat.modals.create_failed", &[("error", &e)]);
                    log::error!("create P2P group failed: {e}");
                }
            }
        }
        None => {
            state.chat.create_group_status = t("chat.modals.no_identity").to_string();
        }
    }
}

// `pub(super)` only because its caller (`draw`, the page frame) stayed in
// `chat.rs`.
pub(super) fn draw_create_group_modal(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let mut open = state.chat.show_create_group_modal;
    widgets::dialog(ctx, theme, "create_group_dialog", t("chat.modals.create_group_title"), &mut open, |ui| {
        ui.set_min_width(300.0);

        // After a successful create, this modal flips to a "share the ticket"
        // view so the user can copy/share it immediately (the most common
        // next step after creating a group).
        if let Some(ticket) = state.chat.create_group_ticket.clone() {
            ui.label(RichText::new(t("chat.modals.group_created")).strong());
            ui.add_space(theme.spacing_xs);
            widgets::glossary_words(ui, theme, t_marked("chat.modals.group_created_share"), theme.font_size_small, theme.text_muted());
            ui.add_space(theme.spacing_sm);
            let mut display = ticket.clone();
            // MONOSPACE, and of every string in this product this is the one
            // that most needs it: base64 is the only alphabet here containing
            // 0, O, I and l at once. base58 (DIDs, the Solana address) omits
            // all four by construction, public keys are lowercase hex, and
            // BIP39 is lowercase a-z, so this ticket is the sole surface where
            // those characters can be confused. Hack, already compiled in, has
            // a dotted zero and a serifed I in its default instance.
            ui.add(
                egui::TextEdit::multiline(&mut display)
                    .font(egui::FontId::monospace(theme.font_size_small))
                    .desired_width(360.0)
                    .desired_rows(3)
                    .interactive(false),
            )
            .hint("chat.modals.ticket_box_hint");
            ui.add_space(theme.spacing_sm);
            ui.horizontal(|ui| {
                if widgets::Button::primary(t("chat.modals.copy_ticket")).hint("chat.modals.copy_ticket_hint").show(ui, theme) {
                    ui.ctx().copy_text(ticket.clone());
                    state.chat.create_group_status = t("chat.modals.ticket_copied").to_string();
                }
                ui.add_space(theme.spacing_sm);
                if widgets::Button::secondary(t("chat.modals.done")).hint("chat.modals.created_done_hint").show(ui, theme) {
                    state.chat.show_create_group_modal = false;
                    state.chat.create_group_ticket = None;
                    state.chat.create_group_status.clear();
                    state.chat.new_group_name.clear();
                }
            });
            if !state.chat.create_group_status.is_empty() {
                ui.add_space(theme.spacing_xs);
                ui.label(
                    RichText::new(&state.chat.create_group_status)
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
            }
        } else {
            // Initial state: name input + Create.
            widgets::form_row(ui, theme, t("chat.modals.group_name"), |ui| {
                widgets::emoji::text_box::show(
                    egui::TextEdit::singleline(&mut state.chat.new_group_name)
                        .desired_width(240.0)
                        .hint_text(t("chat.modals.group_name_placeholder"))
                        .layouter(&mut widgets::emoji::text_box::one_line),
                    ui,
                )
                .response
                .response
                .hint("chat.modals.group_name_hint");
            });

            // History policy for members who join later (operator-requested).
            // Plain-ASCII +/- markers keep the glyph lint happy.
            ui.add_space(theme.spacing_sm);
            ui.label(
                RichText::new(t("chat.modals.history_heading"))
                    .strong()
                    .size(theme.font_size_small),
            );
            ui.add_space(theme.spacing_xs);
            ui.radio_value(&mut state.chat.new_group_share_history, false, t("chat.modals.history_private")).hint("chat.modals.history_private_hint");
            widgets::glossary_words(ui, theme, t_marked("chat.modals.history_private_body"), theme.font_size_small, theme.text_muted());
            ui.add_space(theme.spacing_xs);
            ui.radio_value(&mut state.chat.new_group_share_history, true, t("chat.modals.history_shared")).hint("chat.modals.history_shared_hint");
            ui.label(
                RichText::new(t("chat.modals.history_shared_body"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
            );
            if !state.chat.create_group_status.is_empty() {
                ui.add_space(theme.spacing_xs);
                ui.label(
                    RichText::new(&state.chat.create_group_status)
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
            }
            ui.add_space(theme.spacing_md);
            let name_valid = !state.chat.new_group_name.trim().is_empty();
            // Pressing Enter on the name field also triggers Create — the
            // expected keyboard shortcut for a single-field "name + Create"
            // form (operator feedback 2026-05-28).
            let enter_pressed = name_valid && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let mut do_create = false;
            ui.horizontal(|ui| {
                ui.add_enabled_ui(name_valid, |ui| {
                    if widgets::Button::primary(t("chat.modals.create")).hint("chat.modals.create_hint").show(ui, theme) {
                        do_create = true;
                    }
                });
                ui.add_space(theme.spacing_sm);
                if widgets::Button::secondary(t("common.cancel")).hint("chat.modals.create_cancel_hint").show(ui, theme) {
                    state.chat.show_create_group_modal = false;
                    state.chat.new_group_name.clear();
                    state.chat.new_group_share_history = false;
                    state.chat.create_group_status.clear();
                }
            });
            if do_create || enter_pressed {
                create_p2p_group(state);
            }
        }
    });
    if !open {
        state.chat.show_create_group_modal = false;
        state.chat.create_group_ticket = None;
        state.chat.create_group_status.clear();
        state.chat.new_group_name.clear();
    }
}

// ─────────────────────────────── Join Group Modal ──────────────────────

// `pub(super)` only because its caller (`draw`, the page frame) stayed in
// `chat.rs`.
pub(super) fn draw_join_group_modal(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let mut open = state.chat.show_join_group_modal;
    widgets::dialog(ctx, theme, "join_group_dialog", t("chat.modals.join_group_title"), &mut open, |ui| {
        ui.set_min_width(360.0);

        // After a successful join, the modal flips into a visible "✅ Joined"
        // confirmation so the user gets clear feedback (instead of the modal
        // closing silently — operator feedback 2026-05-28).
        if let Some(joined_name) = state.chat.join_group_result.clone() {
            crate::gui::widgets::emoji::label(ui, RichText::new(tf("chat.modals.joined_group", &[("group", &joined_name)])).strong());
            ui.add_space(theme.spacing_xs);
            ui.label(
                RichText::new(t("chat.modals.joined_body"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            ui.add_space(theme.spacing_md);
            if widgets::Button::primary(t("chat.modals.done")).hint("chat.modals.joined_done_hint").show(ui, theme) {
                state.chat.show_join_group_modal = false;
                state.chat.join_group_result = None;
                state.chat.join_group_invite_code.clear();
                state.chat.join_group_status.clear();
            }
        } else {
            widgets::glossary_words(ui, theme, t_marked("chat.modals.join_intro"), theme.font_size_small, theme.text_muted());
            ui.add_space(theme.spacing_sm);
            widgets::form_row(ui, theme, t("chat.modals.invite_ticket"), |ui| {
                // Monospace for the same reason as the ticket display above:
                // base64 is the one alphabet here where 0, O, I and l coexist,
                // and this field is where a mistyped character silently fails
                // a join.
                ui.add(
                    egui::TextEdit::multiline(&mut state.chat.join_group_invite_code)
                        .font(egui::FontId::monospace(theme.font_size_small))
                        .desired_width(360.0)
                        .desired_rows(3)
                        .hint_text(t("chat.modals.ticket_placeholder")),
                )
                .hint("chat.modals.ticket_input_hint");
            });

            if !state.chat.join_group_status.is_empty() {
                ui.add_space(theme.spacing_xs);
                ui.label(
                    RichText::new(&state.chat.join_group_status)
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
            }

            ui.add_space(theme.spacing_md);

            let code_valid = !state.chat.join_group_invite_code.trim().is_empty();
            let mut do_join = false;
            ui.horizontal(|ui| {
                ui.add_enabled_ui(code_valid, |ui| {
                    if widgets::Button::primary(t("chat.invite.join")).hint("chat.modals.join_hint").show(ui, theme) {
                        do_join = true;
                    }
                });
                ui.add_space(theme.spacing_sm);
                if widgets::Button::secondary(t("common.cancel")).hint("chat.modals.join_cancel_hint").show(ui, theme) {
                    state.chat.show_join_group_modal = false;
                    state.chat.join_group_status.clear();
                }
            });
            if do_join {
                // P2P signed-object join (chat/p2p_groups.rs), which asks the
                // protected setup's PIN first when it is on (step G).
                let ticket = state.chat.join_group_invite_code.trim().to_string();
                super::join_group_with_ticket(state, &ticket);
            }
        }
    });
    if !open {
        state.chat.show_join_group_modal = false;
        state.chat.join_group_status.clear();
        state.chat.join_group_result = None;
        state.chat.join_group_invite_code.clear();
    }
}

/// The "what is the Commons?" explainer, opened from the ? on the COMMONS
/// section header. Plain language, whole story: bridged rooms, how a
/// message travels, what stays local, and how servers come to trust each
/// other -- the inline-first rule (explanations live ON the thing).
// `pub(super)` only because its caller (`draw_commons_section`, which stayed
// with the commons helpers in `chat.rs`) is outside this file.
pub(super) fn draw_commons_info_modal(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if !state.chat.show_commons_info {
        return;
    }
    let mut open = true;
    // A popup like every other (widgets::dialog, gui/layers.rs): its shade covers the menus, and
    // Back, Escape or a click outside it close it.
    widgets::dialog(ctx, theme, "commons_info_dialog", t("chat.modals.commons_title"), &mut open, |ui| {
            ui.set_max_width(440.0);
            // Each paragraph by key, with its glossary marks (the first use of a word on this card).
            let paragraphs = [
                t_marked("chat.modals.commons_what"),
                t_marked("chat.modals.commons_travel"),
                t_marked("chat.modals.commons_trust"),
                t_marked("chat.modals.commons_local"),
                t_marked("chat.modals.commons_sidebar"),
            ];
            for marked in paragraphs {
                widgets::glossary_words(ui, theme, marked, theme.font_size_body, theme.text_primary());
                ui.add_space(theme.spacing_sm);
            }
            ui.add_space(theme.spacing_xs);
            ui.vertical_centered(|ui| {
                if widgets::Button::secondary(t("common.close")).hint("chat.modals.commons_close_hint").show(ui, theme) {
                    state.chat.show_commons_info = false;
                }
            });
    });
    if !open {
        state.chat.show_commons_info = false;
    }
}

// ─────────────────────────────── Help Modal ──────────────────────────────

// `pub(super)` only because its caller (`draw`, the page frame) stayed in
// `chat.rs`.
pub(super) fn draw_help_modal(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let mut open = state.shell.show_help_modal;
    widgets::dialog(ctx, theme, "slash_commands_dialog", t("chat.modals.help_title"), &mut open, |ui| {
        ui.set_min_width(420.0);
        ScrollArea::vertical()
            .id_salt("help_modal_scroll")
            .auto_shrink([false, false])
            .max_height(440.0)
            .show(ui, |ui| {
                    let section_color = theme.info();
                    let cmd_color = theme.text_primary();
                    let desc_color = theme.text_muted();

                    // General
                    ui.label(RichText::new(t("chat.modals.help_general")).size(theme.font_size_body + 2.0).color(section_color).strong());
                    ui.add_space(4.0);
                    let general_cmds = [
                        ("/help", t("chat.modals.cmd.help")),
                        ("/link", t("chat.modals.cmd.link")),
                        ("/revoke <key_prefix>", t("chat.modals.cmd.revoke")),
                        ("/users", t("chat.modals.cmd.users")),
                        ("/report <name> [reason]", t("chat.modals.cmd.report")),
                        // NOTE: /dm was removed server-side in v0.279 (it stored
                        // plaintext) — DMs go through the DM panel, which encrypts.
                        ("/dms", t("chat.modals.cmd.dms")),
                        ("/edit <text>", t("chat.modals.cmd.edit")),
                        ("/pins", t("chat.modals.cmd.pins")),
                        ("/friend-code", t("chat.modals.cmd.friend_code")),
                        ("/redeem <code>", t("chat.modals.cmd.redeem")),
                        ("/server-list", t("chat.modals.cmd.server_list")),
                    ];
                    for (cmd, desc) in &general_cmds {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(*cmd).size(theme.font_size_body).color(cmd_color).monospace());
                            ui.label(RichText::new(*desc).size(theme.font_size_small).color(desc_color));
                        });
                        ui.add_space(2.0);
                    }

                    ui.add_space(10.0);
                    ui.label(RichText::new(t("chat.modals.help_moderator")).size(theme.font_size_body + 2.0).color(theme.warning()).strong());
                    ui.add_space(4.0);
                    let mod_cmds = [
                        ("/kick <name>", t("chat.modals.cmd.kick")),
                        ("/mute <name>", t("chat.modals.cmd.mute")),
                        ("/unmute <name>", t("chat.modals.cmd.unmute")),
                        ("/pin", t("chat.modals.cmd.pin")),
                        ("/unpin <N>", t("chat.modals.cmd.unpin")),
                        ("/invite", t("chat.modals.cmd.invite")),
                    ];
                    for (cmd, desc) in &mod_cmds {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(*cmd).size(theme.font_size_body).color(cmd_color).monospace());
                            ui.label(RichText::new(*desc).size(theme.font_size_small).color(desc_color));
                        });
                        ui.add_space(2.0);
                    }

                    ui.add_space(10.0);
                    ui.label(RichText::new(t("chat.modals.admin")).size(theme.font_size_body + 2.0).color(theme.danger()).strong());
                    ui.add_space(4.0);
                    let admin_cmds = [
                        ("/ban <name>", t("chat.modals.cmd.ban")),
                        ("/unban <name>", t("chat.modals.cmd.unban")),
                        ("/mod <name>", t("chat.modals.cmd.mod")),
                        ("/unmod <name>", t("chat.modals.cmd.unmod")),
                        ("/verify <name>", t("chat.modals.cmd.verify")),
                        ("/donor <name>", t("chat.modals.cmd.donor")),
                        ("/unverify <name>", t("chat.modals.cmd.unverify")),
                        ("/lockdown", t("chat.modals.cmd.lockdown")),
                        ("/wipe", t("chat.modals.cmd.wipe")),
                        ("/wipe-all", t("chat.modals.cmd.wipe_all")),
                        ("/gc", t("chat.modals.cmd.gc")),
                        ("/channel-create <name> [--readonly] [desc]", t("chat.modals.cmd.channel_create")),
                        ("/channel-delete <name>", t("chat.modals.cmd.channel_delete")),
                        ("/channel-readonly <name>", t("chat.modals.cmd.channel_readonly")),
                        ("/channel-reorder <name> <pos>", t("chat.modals.cmd.channel_reorder")),
                        ("/name-release <name>", t("chat.modals.cmd.name_release")),
                        ("/reports", t("chat.modals.cmd.reports")),
                        ("/reports-clear", t("chat.modals.cmd.reports_clear")),
                    ];
                    for (cmd, desc) in &admin_cmds {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(*cmd).size(theme.font_size_body).color(cmd_color).monospace());
                            ui.label(RichText::new(*desc).size(theme.font_size_small).color(desc_color));
                        });
                        ui.add_space(2.0);
                    }

                    ui.add_space(10.0);
                    ui.label(RichText::new(t("chat.modals.help_federation")).size(theme.font_size_body + 2.0).color(theme.success()).strong());
                    ui.add_space(4.0);
                    let fed_cmds = [
                        ("/server-add <url> [name]", t("chat.modals.cmd.server_add")),
                        ("/server-remove <id>", t("chat.modals.cmd.server_remove")),
                        ("/server-trust <id> <0-3>", t("chat.modals.cmd.server_trust")),
                        ("/server-federate <channel>", t("chat.modals.cmd.server_federate")),
                        ("/server-connect", t("chat.modals.cmd.server_connect")),
                    ];
                    for (cmd, desc) in &fed_cmds {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(*cmd).size(theme.font_size_body).color(cmd_color).monospace());
                            ui.label(RichText::new(*desc).size(theme.font_size_small).color(desc_color));
                        });
                        ui.add_space(2.0);
                    }

                    ui.add_space(10.0);
                    ui.label(RichText::new(t("chat.modals.help_formatting")).size(theme.font_size_body + 2.0).color(section_color).strong());
                    ui.add_space(4.0);
                    ui.label(RichText::new(t("chat.modals.help_format_marks")).size(theme.font_size_body).color(desc_color));
                    ui.label(RichText::new(t("chat.modals.help_format_bullets")).size(theme.font_size_body).color(desc_color));
                    ui.label(RichText::new(t("chat.modals.help_format_enter")).size(theme.font_size_body).color(desc_color));
                    ui.label(RichText::new(t("chat.modals.help_format_reply")).size(theme.font_size_body).color(desc_color));
                });
    });
    if !open {
        state.shell.show_help_modal = false;
    }
}

/// Render the unencrypted-DM confirmation modal if one is pending.
/// Pops up when the user clicked Send on a DM that we couldn't encrypt
/// (B3 fix). User must explicitly confirm "Send unencrypted" or cancel
/// — no silent plaintext fallback. Call from chat::draw.
/// Incoming 1:1 voice call — Accept / Decline (v0.703). Mirrors the web's
/// incoming-call overlay; the control protocol is chat-voice-calls.js's
/// `voice_call` ring/accept/reject/hangup. Before this, native silently
/// discarded the ring and a web caller rang forever.
/// The incoming call's card, by id (its English title, as egui named it before it took a layer; the
/// title it shows is `chat.modals.incoming_call`, so the id stays the same in every language).
const INCOMING_CALL: &str = "Incoming call"; // i18n-exempt: an id, never shown

/// Where a call's bar stands in the urgent band: under the incoming call's card while one rings.
fn call_bar_top(ctx: &egui::Context, theme: &Theme, state: &GuiState) -> f32 {
    let top = layers::urgent_top(ctx, theme, state.shell.active_page);
    let card = state.calls.call_incoming.as_ref().and_then(|_| ctx.memory(|m| m.area_rect(egui::Id::unique(INCOMING_CALL))));
    card.map_or(top, |r| top + r.height() + theme.spacing_sm)
}

pub(crate) fn draw_incoming_call_modal(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let (peer_key, peer_name) = match state.calls.call_incoming.clone() {
        Some(p) => p,
        None => return,
    };
    let mut accept = false;
    let mut decline = false;
    // The urgent band (layer 2, gui/layers.rs): at the top centre under the menus, over any popup
    // (the operator, 2026-11-03: "Yes."), never taking its typing; Back and Escape leave it alone.
    let top = layers::urgent_top(ctx, theme, state.shell.active_page);
    layers::window(ctx, egui::Id::unique(INCOMING_CALL), t("chat.modals.incoming_call"), layers::Layer::Urgent)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_TOP, [0.0, top])
        .fixed_size(egui::Vec2::new(340.0, 0.0))
        .frame(egui::Frame::window(&ctx.global_style()).fill(theme.bg_card()))
        .show_fitted(ctx, |ui| {
            ui.add_space(theme.spacing_sm);
            crate::gui::widgets::emoji::label(ui,
                RichText::new(&peer_name)
                    .size(theme.font_size_heading)
                    .color(theme.text_primary())
                    .strong(),
            );
            ui.label(
                RichText::new(t("chat.modals.calling_you"))
                    .size(theme.font_size_body)
                    .color(theme.text_secondary()),
            );
            ui.add_space(theme.spacing_sm);
            ui.horizontal(|ui| {
                if widgets::Button::primary(t("chat.modals.accept")).hint("chat.modals.accept_call_hint").show(ui, theme) {
                    accept = true;
                }
                if widgets::Button::danger(t("chat.modals.decline")).hint("chat.modals.decline_call_hint").show(ui, theme) {
                    decline = true;
                }
            });
            ui.add_space(theme.spacing_xs);
        });
    // Accept goes through the call gate first (chat/call_gate.rs): a device that cannot carry the
    // call says so, and the call keeps ringing while its card is open.
    let accept = accept && super::call_gate::clear(state, super::call_gate::CallIntent::Answer { key: peer_key.clone(), name: peer_name.clone() });
    if accept || decline {
        super::call_gate::reply_to_ring(state, peer_key, peer_name, accept);
    }
}

/// The in-call bar for an active 1:1 call (v0.703): who, connection state,
/// Mute, Hang up. Also shows a "Calling ... / Cancel" bar while an outgoing
/// call rings (v0.705). Anchored top-center so it stays visible over the chat.
pub(crate) fn draw_call_bar(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    super::call_gate::draw(ctx, theme, state); // a call held by the call gate: its card
    super::voice_note::tick(ctx, state); // voice messages: a recording's end, its sealed send
    // Outgoing ring (waiting for the callee to accept).
    if let Some((_, peer_name)) = state.calls.call_outgoing.clone() {
        let mut cancel = false;
        let top = call_bar_top(ctx, theme, state);
        layers::window(ctx, egui::Id::unique("call_bar_ringing"), "call_bar_ringing", layers::Layer::Urgent)
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, top])
            .frame(egui::Frame::window(&ctx.global_style()).fill(theme.bg_card()))
            .show_fitted(ctx, |ui| {
                ui.horizontal(|ui| {
                    crate::gui::widgets::emoji::label(ui,
                        RichText::new(tf("chat.modals.calling", &[("name", &peer_name)]))
                            .size(theme.font_size_body)
                            .color(theme.text_primary())
                            .strong(),
                    );
                    if widgets::Button::danger(t("common.cancel")).hint("chat.modals.cancel_call_hint").show(ui, theme) {
                        cancel = true;
                    }
                });
            });
        if cancel {
            cancel_outgoing_call(state);
        }
        return;
    }

    let (peer_key, peer_name) = match state.calls.call_active.clone() {
        Some(p) => p,
        None => return super::call_relay_bar::draw_room_bar(ctx, theme, state), // step E's line for a voice room
    };
    let connected = state.calls.voice_connected_peers.contains(&peer_key);
    // Step E: when the call cannot go through the server, say so instead of "connecting...".
    let relay_line = state.calls.call_relay.line_for(&crate::net::call_relay::CallScope::Call(peer_key.clone()));
    let route_line = state.calls.call_relay.route_line_for(&crate::net::call_relay::CallScope::Call(peer_key.clone()));
    let mut hangup = false;
    let mut toggle_mute = false;
    let muted = state.calls.call_muted;
    let top = call_bar_top(ctx, theme, state);
    layers::window(ctx, egui::Id::unique("call_bar"), "call_bar", layers::Layer::Urgent)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_TOP, [0.0, top])
        .frame(egui::Frame::window(&ctx.global_style()).fill(theme.bg_card()))
        .show_fitted(ctx, |ui| {
            ui.horizontal(|ui| {
                crate::gui::widgets::emoji::label(ui,
                    RichText::new(tf("chat.modals.in_call", &[("name", &peer_name)]))
                        .size(theme.font_size_body)
                        .color(theme.text_primary())
                        .strong(),
                );
                let (status, color) = if connected {
                    (t("chat.page.connected"), theme.success())
                } else if relay_line.is_some() {
                    (t("chat.modals.call_not_connected"), theme.warning())
                } else {
                    (t("chat.modals.call_connecting"), theme.warning())
                };
                ui.label(RichText::new(status).size(theme.font_size_small).color(color));
                let mute_label = if muted { t("chat.modals.call_unmute") } else { t("chat.modals.call_mute") };
                let mute_hint = if muted { "chat.modals.call_unmute_hint" } else { "chat.modals.call_mute_hint" };
                if widgets::Button::secondary(mute_label).hint(mute_hint).show(ui, theme) {
                    toggle_mute = true;
                }
                if widgets::Button::danger(t("chat.modals.hang_up")).hint("chat.modals.hang_up_hint").show(ui, theme) {
                    hangup = true;
                }
            });
            if muted {
                ui.label(
                    RichText::new(humanity_core::i18n::t("calls.muted_line"))
                        .size(theme.font_size_small)
                        .color(theme.warning()),
                );
            }
            if let Some(line) = relay_line {
                super::call_relay_bar::relay_line(ui, theme, line);
            }
            // Over the stream route (TURN over TLS on port 443, 2026-12-08): how the call goes.
            if let Some(line) = route_line {
                super::call_relay_bar::route_line(ui, theme, line);
            }
            super::call_gate::voice_failed_line(ui, theme); // the microphone would not open: said, not silent
        });
    if toggle_mute {
        state.calls.call_muted = !state.calls.call_muted;
    }
    if hangup {
        hang_up_call(state);
    }
}

/// Hang up the 1:1 call: the call bar's Hang up, and closing the window into the tray
/// (`voice_room::leave_all_voice`). Tells the peer, ends the call here, and drops the connection.
pub(crate) fn hang_up_call(state: &mut GuiState) {
    let Some((peer_key, _)) = state.calls.call_active.take() else { return };
    if let Some(ref client) = state.chat.ws_client {
        let _ = client.send(&serde_json::json!({
            "type": "voice_call",
            "from": state.profile.profile_public_key,
            "to": peer_key,
            "action": "hangup",
        }).to_string());
    }
    state.calls.call_muted = false;
    state.calls.voice_connected_peers.remove(&peer_key);
    // Drop the str0m connection NOW; leaving it to ICE timeout would
    // make on_voice_offer's already-connected guard refuse this peer's
    // next call for ~30s.
    if let Some(ref webrtc) = state.calls.webrtc {
        webrtc.close_peer(peer_key);
    }
}

/// Cancel the outgoing ring: the ringing bar's Cancel, and closing the window into the tray.
pub(crate) fn cancel_outgoing_call(state: &mut GuiState) {
    let Some((peer_key, _)) = state.calls.call_outgoing.take() else { return };
    if let Some(ref client) = state.chat.ws_client {
        let _ = client.send(&serde_json::json!({
            "type": "voice_call",
            "from": state.profile.profile_public_key,
            "to": peer_key,
            "action": "hangup",
        }).to_string());
    }
    state.calls.call_outgoing_deadline = None;
}

