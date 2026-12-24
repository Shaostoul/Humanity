//! ADD AND INVITE ON A PERSON'S CARD (2026-11-30; docs/design/chat-layout.md, "Finding and adding
//! people"). The card (chat/modals.rs `draw_user_modal`) is where a person found in the People
//! list, or by their code, is connected with, in one tap:
//!
//! - **Add** for someone you do not follow and who does not follow you: it sends the contact
//!   request (engine/reach.rs `send_contact_request`, the request that carries only your name and
//!   your pass for them), which they accept or ignore; asking counts as following them once the
//!   server took it. Before, the card's Follow sent a follow notice that the person's gate refuses
//!   on the safe default ("Who can reach me: Friends"), and only then offered Send request: three
//!   steps and a refusal for a person new to apps. Follow back (they follow you) and Unfollow are
//!   as they were. Nothing is sent until the button is tapped, opened from a code or not.
//! - **Invite to a group or room**, for a friend (an invitation goes in a direct message, which
//!   their gate lets a friend's through): your groups and this server's rooms in a list under the
//!   button. A group's invitation is the group's own 7-day invite ticket (chat/p2p_groups.rs
//!   `invite_to_group`), sent sealed in your conversation with them as an invitation they open
//!   with Join (people/group_invite.rs), so nobody copies and pastes a ticket; a room's is its
//!   link, which the app opens in place (chat/channel_link.rs).
//! - **Bring into the shared world**, for a friend while you are in it, on a server whose owner lets friends go ahead of
//!   the line (engine/world_line.rs, 2026-12-24).
//!
//! Where the request's answer is shown (sent, or why not) lives in egui's memory per person, as
//! does whether the invite list is open. Every word is by key, every control has its hint.

use egui::{Id, RichText};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;

/// How you stand with someone, for the card's relationship button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Standing {
    /// Yourself: no button.
    Me,
    /// You follow them (friends or not): Unfollow.
    Following,
    /// They follow you and you do not follow them: Follow back.
    FollowsYou,
    /// A request to them is on its way or was taken by the server: nothing to press.
    Asked,
    /// Neither follows the other: Add.
    Stranger,
}

/// How you stand with `key`.
pub(crate) fn standing(state: &GuiState, key: &str) -> Standing {
    if key == state.profile.profile_public_key {
        return Standing::Me;
    }
    let following = state.chat.chat_following_keys.contains(key) || state.chat.chat_friends.iter().any(|f| f.public_key == key);
    if following {
        return Standing::Following;
    }
    if state.chat.chat_followers.contains(key) {
        return Standing::FollowsYou;
    }
    let asked = state.chat.reach.refused.get(key) == Some(&crate::net::reach::Refusal::RequestSent) || state.chat.pending_puts.has_peer(key);
    if asked { Standing::Asked } else { Standing::Stranger }
}

/// Whether you and `key` are friends (each follows the other): an invitation reaches them.
pub(crate) fn friends(state: &GuiState, key: &str) -> bool {
    standing(state, key) == Standing::Following && state.chat.chat_followers.contains(key)
}

fn status_id(key: &str) -> Id {
    Id::unique(("chat_card_add_status", key))
}

/// Send `key` the contact request (Add's tap): the answer to show under the card's buttons.
pub(crate) fn add(state: &mut GuiState, key: &str) -> String {
    match crate::engine::reach::send_contact_request(state, key) {
        Ok(()) if standing(state, key) == Standing::Asked => t("chat.card.request_sent").to_string(),
        // The protected setup's PIN prompt is open instead: nothing went yet.
        Ok(()) => String::new(),
        Err(why) => why,
    }
}

/// The relationship button, in the card's right-hand column: Unfollow, Follow back, Add, or a
/// disabled Request sent.
pub(crate) fn draw_follow(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, key: &str) {
    let blocked = crate::engine::block::is_blocked(state, key); // no Add until Unblock (step C)
    match standing(state, key) {
        Standing::Me => {}
        Standing::Following => {
            if widgets::Button::secondary(t("chat.card.unfollow")).hint("chat.card.unfollow_hint").full_width().show(ui, theme) {
                // Follows removal (2026-08-24): a sealed control message to the peer; the server
                // stores no edges.
                crate::engine::dm::set_follow(state, key, false);
            }
        }
        Standing::FollowsYou => {
            if widgets::Button::success(t("chat.card.follow_back")).hint("chat.card.follow_back_hint").disabled(blocked).full_width().show(ui, theme) {
                // Following back makes a friend: the follow notice and the passes (engine/dm.rs).
                crate::engine::dm::set_follow(state, key, true);
                // Step G: with the protected setup on the PIN prompt may be open instead.
                let followed = state.chat.dm_store.as_ref().map_or(true, |s| s.is_following(key));
                if followed {
                    state.chat.chat_following_keys.insert(key.to_string());
                    if !state.chat.chat_friends.iter().any(|f| f.public_key == key) {
                        if let Some(u) = state.chat.chat_users.iter().find(|u| u.public_key == key).cloned() {
                            state.chat.chat_friends.push(u);
                        }
                    }
                }
            }
        }
        Standing::Asked => {
            widgets::Button::secondary(t("chat.card.request_sent_button")).hint("chat.card.request_sent_hint").disabled(true).full_width().show(ui, theme);
        }
        Standing::Stranger => {
            if widgets::Button::success(t("chat.card.add")).hint("chat.card.add_hint").disabled(blocked).full_width().show(ui, theme) {
                let said = add(state, key);
                ui.ctx().data_mut(|d| d.insert_temp(status_id(key), said));
            }
        }
    }
}

/// Under the card's buttons: what Add's tap came to (sent, or why not), and, for a card opened
/// from the person's code, what Add will do.
pub(crate) fn draw_note(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, key: &str, name: &str) {
    let said = ui.ctx().data(|d| d.get_temp::<String>(status_id(key))).unwrap_or_default();
    let from_code = super::add_link::card_from_code(ui.ctx(), key) && standing(state, key) == Standing::Stranger;
    let line = if !said.is_empty() {
        said
    } else if from_code {
        tf("chat.card.from_code", &[("name", &name)])
    } else {
        return;
    };
    ui.add_space(theme.spacing_xs);
    ui.add(egui::Label::new(RichText::new(line).size(theme.font_size_small).color(theme.text_secondary())).wrap());
}

fn invite_open_id(key: &str) -> Id {
    Id::unique(("chat_card_invite_open", key))
}

/// Invite to a group or room, for a friend: the button, and under it while open your groups and
/// this server's rooms, a tap on one sending its invitation in your conversation with them.
pub(crate) fn draw_invite(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, key: &str, name: &str) -> bool {
    if !friends(state, key) {
        return false;
    }
    let id = invite_open_id(key);
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    ui.add_space(theme.spacing_sm);
    if widgets::Button::secondary(t("chat.card.invite")).hint("chat.card.invite_hint").full_width().show(ui, theme) {
        open = !open;
    }
    let mut sent = false;
    if open {
        let groups: Vec<(String, String)> = state.chat.p2p_groups.iter().map(|g| (g.group_id.clone(), g.name.clone())).collect();
        let rooms: Vec<String> = state.chat.chat_channels.iter().filter(|c| !c.id.starts_with("dm:")).map(|c| c.id.clone()).collect();
        if groups.is_empty() && rooms.is_empty() {
            ui.add(egui::Label::new(RichText::new(t("chat.card.invite_none")).size(theme.font_size_small).color(theme.text_muted())).wrap());
        }
        if !groups.is_empty() {
            ui.label(RichText::new(t("chat.card.invite_groups")).size(theme.font_size_small).color(theme.text_muted()));
        }
        for (gid, gname) in &groups {
            let label = if gname.trim().is_empty() { gid.clone() } else { gname.clone() };
            if widgets::Button::secondary(&label).hint("chat.card.invite_group_hint").full_width().show(ui, theme) {
                sent |= invite_to_group(ui.ctx(), state, key, name, gid, gname);
            }
        }
        if !rooms.is_empty() {
            ui.label(RichText::new(t("chat.card.invite_rooms")).size(theme.font_size_small).color(theme.text_muted()));
        }
        for room in &rooms {
            if widgets::Button::secondary(&format!("# {room}")).hint("chat.card.invite_room_hint").full_width().show(ui, theme) {
                sent |= invite_to_room(state, key, name, room);
            }
        }
    }
    if sent {
        open = false;
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, open));
    sent
}

/// A friend goes ahead of the line for the shared world you are in, where the server allows it. What came of it is a
/// notice, which never says whether they are waiting.
pub(crate) fn draw_bring(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, key: &str) {
    if !state.world_people.line.friends_ahead || !friends(state, key) {
        return;
    }
    ui.add_space(theme.spacing_sm);
    if widgets::Button::secondary(t("chat.card.bring")).hint("chat.card.bring_hint").full_width().show(ui, theme) {
        state.world_people.line.bring = Some(key.to_string());
    }
}

/// Open the conversation with `key` (listing it if it is new), as the card's Message does.
fn open_conversation(state: &mut GuiState, key: &str, name: &str) {
    if !state.chat.chat_dms.iter().any(|d| d.user_key == key) {
        state.chat.chat_dms.push(crate::gui::ChatDm {
            user_name: name.to_string(),
            user_key: key.to_string(),
            last_message: String::new(),
            timestamp: String::new(),
            unread: false,
        });
    }
    if state.chat.chat_active_channel != format!("dm:{key}") {
        super::super::open_dm_conversation(state, key);
    }
}

/// Mint group `gid`'s invite ticket and send it to `key` as an invitation in your conversation
/// with them, which opens. True when it went. With the protected setup on, the PIN is asked first
/// and nothing goes (its right answer copies the ticket, as the group's Copy invite does).
pub(crate) fn invite_to_group(ctx: &egui::Context, state: &mut GuiState, key: &str, name: &str, gid: &str, gname: &str) -> bool {
    let Some(ticket) = super::super::invite_to_group(state, gid, gname) else {
        if !state.chat.p2p_group_invite_status.is_empty() {
            let now = ctx.input(|i| i.time);
            state.toast(state.chat.p2p_group_invite_status.clone(), crate::gui::ToastKind::Error, now);
        }
        return false;
    };
    open_conversation(state, key, name);
    let sent = super::super::send_composed_content(state, &super::group_invite::text_for(&ticket));
    state.chat.p2p_group_invite_status.clear();
    if sent {
        state.chat.chat_user_modal_open = false;
    }
    sent
}

/// Send `key` the link of `room` on this server, in your conversation with them, which opens.
pub(crate) fn invite_to_room(state: &mut GuiState, key: &str, name: &str, room: &str) -> bool {
    let Some((link, _)) = super::super::channel_link::channel_address(&state.servers.server_url, room) else { return false };
    open_conversation(state, key, name);
    let text = tf("chat.card.invite_room_text", &[("room", &room), ("link", &link)]);
    let sent = super::super::send_composed_content(state, &text);
    if sent {
        state.chat.chat_user_modal_open = false;
    }
    sent
}
