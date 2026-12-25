//! The chat page's PEOPLE surface: the right rail, which lists who you can talk to (Friends, then
//! the current server's Members), every person through the single `draw_user_row` that owns what a
//! person looks like in this page (identicon, presence dot, role badge, name colour).
//!
//! The live strip that stood across the top of the page (v0.1150: Go Live, Open Studio, the streams
//! live now) left the Chat page on 2026-11-23 (operator, on his phone: "the go live and open studio
//! buttons could be hidden in the studio page instead of also being in the chat page"): going live,
//! its status and the stream's address are the Studio page's, and the streams live now are listed
//! on the Watch page, each with Watch.
//!
//! Extracted VERBATIM from `gui/pages/chat.rs` (file-size ratchet), which stood
//! at 9,053 lines against an 8,000 budget. Third of four clusters out in that
//! pass. The only delta beyond the move was a `pub(super)` prefix on
//! `draw_right_panel`, whose caller (`draw`, the page frame) stayed behind.
//!
//! Takes `use super::*` like the page's other children, so the shared section
//! headers, `name_color`, the role-badge painter and the page's imports all
//! arrive without any of them being widened.

use super::*;
use crate::engine::member_rows::{self, Row};

// `pub(super)` only because its caller (`draw`, the page frame) stayed in
// `chat.rs`; it was private when the two lived in one file.
pub(super) fn draw_right_panel(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ScrollArea::vertical()
        .id_salt("chat_right_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // My code: the QR code and link that let someone add you (chat/people/my_code.rs).
            ui.add_space(4.0);
            super::people::my_code::button(ui, theme);
            ui.add_space(4.0);
            // Scan someone's My code (2026-12-08, gui/scan/): on a desktop the scanner says scanning
            // is on the phone and takes the link pasted instead.
            crate::gui::scan::button(ui, theme, state);
            ui.add_space(4.0);

            // ── Friends Section ──
            draw_friends_section(ui, theme, state);

            ui.add_space(4.0);

            // ── Server Members Section ──
            draw_members_section(ui, theme, state);
        });
}

/// Shared user row renderer for both friends and members lists.
/// Ensures consistent spacing, hover, click handling, and layout.
fn draw_user_row(ui: &mut egui::Ui, theme: &Theme, row: &Row, state: &mut GuiState, ctx_time: f64) {
    // Somebody of the list whose whole key this app has not needed yet has none here
    // (engine/member_rows.rs): their row is as anyone's, and a click asks for it first.
    let (name, public_key, role, status) = (row.name.as_str(), row.key.as_str(), row.role.as_str(), row.status.as_str());
    let is_modal_target = state.chat.chat_user_modal_open
        && !public_key.is_empty()
        && state.chat.chat_user_modal_key == public_key;

    // A line of the body text tall, as every sidebar row (chat/channel_row.rs, BUG-243).
    let row_height = super::channel_row::text_row_height(ui, theme);
    let (full_rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), row_height),
        egui::Sense::click(),
    );

    if ui.is_rect_visible(full_rect) {
        let bg = if response.hovered() {
            theme.bg_tertiary()
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(full_rect, 0.0, bg);

        // RGB border when this user's modal is open
        if is_modal_target {
            let border_color = crate::gui::widgets::row::rgb_from_time(ctx_time);
            ui.painter().rect_stroke(
                full_rect, 2.0,
                egui::Stroke::new(1.5_f32, border_color),
                egui::epaint::StrokeKind::Inside,
            );
            ui.ctx().request_repaint();
        }

        let mut cx = full_rect.left() + theme.item_padding;
        let cy = full_rect.center().y;

        // Online/offline dot
        let dot_color = match status {
            "offline" => theme.text_muted(),
            "away" => theme.warning(),
            "busy" | "dnd" => theme.danger(),
            _ => theme.success(),
        };
        let dot_r = theme.status_dot_size / 2.0;
        ui.painter().circle_filled(egui::pos2(cx + dot_r, cy), dot_r, dot_color);
        cx += theme.status_dot_size + 4.0;

        // Name (muted for someone offline, or someone we blocked, step C)
        let blocked = crate::engine::block::is_blocked(state, public_key);
        let nc = if status == "offline" || blocked { theme.text_muted() } else { theme.text_primary() };
        // Its emoji drawn as the pack's pictures (docs/design/emoji.md, "Names in labels"), laid out
        // once: the rectangle it took moves the role badges past it.
        let name_rect = crate::gui::widgets::emoji::text(
            ui.painter(),
            egui::pos2(cx, cy),
            egui::Align2::LEFT_CENTER,
            name,
            egui::FontId::proportional(theme.body_size),
            nc,
        );
        cx += name_rect.width() + 4.0;

        // Role badge (single letter pill)
        if !role.is_empty() && role != "member" {
            // Same role -> token mapping as widgets::role_badge, so the single
            // badge palette in theme.ron drives every role pill in the app.
            let (badge_color, badge_letter) = match role {
                "admin" => (theme.badge_admin(), "A"),
                "mod" | "moderator" => (theme.badge_mod(), "M"),
                "verified" => (theme.badge_verified(), "V"),
                "donor" => (theme.badge_donor(), "D"),
                _ => (theme.text_muted(), "?"),
            };
            let badge_rect = egui::Rect::from_min_size(
                egui::pos2(cx, cy - 7.0),
                Vec2::new(14.0, 14.0),
            );
            ui.painter().rect_filled(badge_rect, CornerRadius::same(3), badge_color);
            ui.painter().text(
                badge_rect.center(),
                egui::Align2::CENTER_CENTER,
                badge_letter,
                egui::FontId::proportional(9.0),
                Color32::WHITE,
            );
            cx += 18.0;
        }

        // "LIVE" when they said "I'm live" in their links (2026-11-29, pages/profile_links.rs): the
        // member list's twin of the profile card's "Streaming live now".
        let now = crate::gui::pages::profile_links::now_ms();
        if humanity_protocol::profile_links::live_shown(row.live, now) || crate::gui::pages::profile_links::live_now(state, public_key, now) {
            let words = humanity_core::i18n::t("profile_links.badge");
            let galley = ui.painter().layout_no_wrap(words.to_string(), egui::FontId::proportional(9.0), theme.text_on_accent());
            let pill = egui::Rect::from_min_size(egui::pos2(cx, cy - 7.0), Vec2::new(galley.size().x + 8.0, 14.0));
            ui.painter().rect_filled(pill, CornerRadius::same(3), theme.danger());
            ui.painter().galley(egui::pos2(pill.left() + 4.0, cy - galley.size().y / 2.0), galley, theme.text_on_accent());
            cx += pill.width() + 4.0;
        }

        // Follow-direction badge (v0.721, mirrors the web peer-list
        // indicators): both-ways arrow = mutual (friends), right arrow =
        // I follow them, left arrow = they follow me (not followed back).
        // Painted shapes, NOT text glyphs — the U+2190 "←" char renders as
        // tofu in the app font (screenshot-confirmed). No badge on my own row.
        if public_key != state.profile.profile_public_key {
            let i_follow = state.chat.chat_following_keys.contains(public_key)
                || state.chat.chat_friends.iter().any(|f| f.public_key == public_key);
            let follows_me = state.chat.chat_followers.contains(public_key);
            let icon_rect = egui::Rect::from_min_size(
                egui::pos2(cx + 2.0, cy - 6.0),
                Vec2::splat(12.0),
            );
            match (i_follow, follows_me) {
                (true, true) => crate::gui::widgets::icons::paint_arrow_both(ui.painter(), icon_rect, theme.success()),
                (true, false) => crate::gui::widgets::icons::paint_arrow_right(ui.painter(), icon_rect, theme.text_muted()),
                (false, true) => crate::gui::widgets::icons::paint_arrow_left(ui.painter(), icon_rect, theme.warning()),
                (false, false) => {}
            }
        }
    }

    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        // Explain the follow-direction arrow on hover.
        let i_follow = state.chat.chat_following_keys.contains(public_key)
            || state.chat.chat_friends.iter().any(|f| f.public_key == public_key);
        let follows_me = state.chat.chat_followers.contains(public_key);
        if crate::engine::block::is_blocked(state, public_key) {
            response.clone().on_hover_text(humanity_core::i18n::t("chat.right_panel.blocked_tip"));
        } else if public_key != state.profile.profile_public_key && (i_follow || follows_me) {
            let txt = match (i_follow, follows_me) {
                (true, true) => humanity_core::i18n::t("chat.right_panel.friends_tip"),
                (true, false) => humanity_core::i18n::t("chat.right_panel.you_follow_tip"),
                (false, true) => humanity_core::i18n::t("chat.right_panel.follows_you_tip"),
                (false, false) => "",
            };
            if !txt.is_empty() {
                response.clone().on_hover_text(txt);
            }
        }
    }
    if response.clicked() {
        member_rows::open(state, row, member_rows::For::Card);
    }
    // Right-click: Report (step D) and Block or Unblock (step C) this person; their profile has
    // both too.
    if public_key.is_empty() {
        response.context_menu(|ui| {
            member_rows::ask_key(state, &row.id);
            ui.label(humanity_core::i18n::t("common.loading"));
        });
    } else if public_key != state.profile.profile_public_key {
        response.context_menu(|ui| {
            super::report_dialog::member_menu(ui, state, public_key);
            super::blocking::member_menu(ui, state, public_key);
        });
    }
}

fn draw_friends_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let collapsed = state.chat.chat_friends_collapsed;
    let friend_count = state.chat.chat_friends.len();

    if section_header(ui, theme, &humanity_core::i18n::tf("chat.right_panel.friends_section", &[("count", &friend_count)]), collapsed, theme.bg_tertiary()) {
        state.chat.chat_friends_collapsed = !state.chat.chat_friends_collapsed;
        state.save_settings();
    }

    if !collapsed {
        ui.spacing_mut().item_spacing.y = theme.row_gap;

        if state.chat.chat_friends.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.label(
                    RichText::new(humanity_core::i18n::t("chat.right_panel.no_friends"))
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
            });
            ui.add_space(4.0);
        }

        let ctx_time = ui.ctx().input(|i| i.time);
        let friends = state.chat.chat_friends.clone();
        for friend in &friends {
            // NO role badge here (v0.693, operator): follows are UNIVERSAL,
            // admin/mod is server-scoped truth -- a mod of one server is not
            // a mod of your friends list. Pass an empty role so the shared
            // row renders name + status only.
            let row = Row { key: friend.public_key.clone(), name: friend.name.clone(), status: friend.status.clone(), ..Default::default() };
            draw_user_row(ui, theme, &row, state, ctx_time);
        }
    }
}

/// Below the last row of the members' list: the next hundred are asked for once it comes near.
pub(crate) fn end_of_list(ui: &mut egui::Ui, state: &mut GuiState) {
    let near = ui.clip_rect().expand(600.0);
    if member_rows::more(state) && near.contains(ui.cursor().left_top()) {
        member_rows::end_shown(state);
    }
}

fn draw_members_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let collapsed = state.chat.chat_members_collapsed;
    let (member_count, _) = member_rows::counts(state);
    let server_name = server_display_name(&state.servers.server_url);

    if section_header(ui, theme, &humanity_core::i18n::aside(&server_name, member_count), collapsed, theme.bg_tertiary()) {
        state.chat.chat_members_collapsed = !state.chat.chat_members_collapsed;
        state.save_settings();
    }

    if !collapsed {
        ui.spacing_mut().item_spacing.y = theme.row_gap;

        // Whoever is here first, then by name; the server keeps it true while it is drawn, and gives the
        // next hundred as the end of it comes near (engine/member_rows.rs).
        member_rows::shows(state, "");
        let users = member_rows::listed(state, "");
        if users.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.label(
                    RichText::new(humanity_core::i18n::t("chat.right_panel.no_users"))
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
            });
            ui.add_space(4.0);
        }

        let ctx_time = ui.ctx().input(|i| i.time);
        for user in &users {
            draw_user_row(ui, theme, user, state, ctx_time);
        }
        end_of_list(ui, state);

        // ── DEV: native WebRTC P2P transport self-test (increment 1) ──
        // Minimal proof button: pick a target peer (the user whose profile
        // modal is open, else the first online user that isn't us) and open a
        // DataChannel to them. On open, lib.rs auto-sends "native p2p test";
        // received frames + open/close show in the in-app Debug console. This
        // is a transport proof, not polished UI — it lives only in native
        // builds and only when a WebRTC manager is up.
        #[cfg(feature = "native")]
        {
            // Resolve a target: prefer the modal-open user, else first online
            // non-self user this app knows the key of.
            let me = state.profile.profile_public_key.clone();
            let target: Option<(String, String)> = {
                let modal_key = if state.chat.chat_user_modal_open {
                    Some(state.chat.chat_user_modal_key.clone())
                } else {
                    None
                };
                modal_key
                    .filter(|k| !k.is_empty() && *k != me)
                    .and_then(|k| {
                        state.chat.chat_users.iter().find(|u| u.public_key == k)
                            .map(|u| (u.public_key.clone(), u.name.clone()))
                    })
                    .or_else(|| {
                        state.chat.chat_users.iter()
                            .find(|u| u.status != "offline" && u.public_key != me && !u.public_key.is_empty())
                            .map(|u| (u.public_key.clone(), u.name.clone()))
                    })
            };

            ui.add_space(6.0);
            // Dev diagnostic, tucked away (operator 2026-07-04: what is this P2P
            // test button?): it hole-punches a direct WebRTC channel to a peer to
            // prove serverless P2P works. Useful when debugging connectivity, not
            // an everyday control -- collapsed by default.
            ui.collapsing(RichText::new(humanity_core::i18n::t("chat.right_panel.dev_tools")).size(theme.font_size_small).color(theme.text_muted()), |ui| {
                if let Some((peer_key, peer_name)) = target {
                    let label = humanity_core::i18n::tf("chat.right_panel.p2p_test", &[("name", &peer_name)]);
                    if widgets::Button::secondary(&label).full_width().hint("chat.right_panel.p2p_test_hint").show(ui, theme) {
                        if let Some(ref webrtc) = state.calls.webrtc {
                            // Arm the one-shot test send for when the channel opens.
                            state.calls.webrtc_test_peer = Some(peer_key.clone());
                            // Offer (honors the offerer rule internally: only the
                            // larger pubkey actually offers; the smaller side waits
                            // for the peer's offer — both presses on both machines
                            // are harmless).
                            webrtc.offer_to(peer_key.clone());
                            humanity_core::debug::push_debug(format!(
                                "WebRTC: P2P test initiated to {}",
                                if peer_key.len() > 12 { humanity_core::text::prefix(&peer_key, 12) } else { &peer_key }
                            ));
                        } else {
                            humanity_core::debug::push_debug("WebRTC: manager not ready (connect to a server first)");
                        }
                    }
                } else {
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new(humanity_core::i18n::t("chat.right_panel.p2p_no_peer"))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                    });
                }
            });
        }
    }
}

