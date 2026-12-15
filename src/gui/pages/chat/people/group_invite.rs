//! AN INVITATION TO A GROUP, sent from a person's card (2026-11-30; people/card_actions.rs). Until
//! now a group invited by a 7-day ticket to copy, send and paste into Join group, which a person
//! new to apps will not follow (gap C6 of docs/design/mobile-pilot.md). Now Invite on a friend's
//! card sends the ticket in your sealed conversation with them, as one message:
//!
//! ```text
//! [[hum:group-invite:v1]]<the ticket>
//! ```
//!
//! The ticket is the group's own (net/api_v2.rs `encode_invite_ticket`: the group's id and name,
//! the invite's id and its secret), so nothing new is minted or stored: the server lets in whoever
//! reveals the secret before the invite runs out, exactly as with a pasted ticket. Both apps draw
//! such a message as an invitation, never as its text (the ticket is a secret): the group's name
//! and Join, which joins at once (chat/p2p_groups.rs `join_group_with_ticket`); "You are in this
//! group" once you are; "You invited them" on the sender's own copy. Joining happens only on the
//! receiver's tap. The group's name comes from the ticket, which the sender wrote, so the card
//! says who invited you beside it. The website's twin: web/chat/chat-people.js `parseInvite`.

use egui::RichText;
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;

/// The message's marker, the same in both apps (web/chat/chat-people.js INVITE_MARKER).
pub(crate) const MARKER: &str = "[[hum:group-invite:v1]]";

/// An invitation read from a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Invite {
    pub ticket: String,
    pub group_id: String,
    pub group_name: String,
}

/// The message that carries `ticket`.
pub(crate) fn text_for(ticket: &str) -> String {
    format!("{MARKER}{}", ticket.trim())
}

/// The invitation `text` carries, if it is one whose ticket reads.
pub(crate) fn parse(text: &str) -> Option<Invite> {
    let ticket = text.strip_prefix(MARKER)?.trim();
    let (group_id, group_name, _, _) = crate::net::api_v2::decode_invite_ticket(ticket).ok()?;
    Some(Invite { ticket: ticket.to_string(), group_id, group_name })
}

/// The words a conversation list or a notice shows for an invitation: never the ticket.
pub(crate) fn preview(inv: &Invite) -> String {
    tf("chat.invite.preview", &[("group", &shown_name(inv))])
}

fn shown_name(inv: &Invite) -> String {
    if inv.group_name.trim().is_empty() { t("chat.invite.unnamed").to_string() } else { inv.group_name.clone() }
}

/// Draw `inv`, from `sender_name` (`mine`: sent by me), under its message row: the group's name
/// and Join, or how it stands. True when Join was tapped.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, inv: &Invite, sender_name: &str, mine: bool, row_bg: egui::Color32) -> bool {
    let joined = state.chat.p2p_groups.iter().any(|g| g.group_id == inv.group_id);
    let mut join = false;
    egui::Frame::NONE.fill(row_bg).inner_margin(egui::Margin { left: 40, right: 8, top: 4, bottom: 6 }).show(ui, |ui| {
        egui::Frame::NONE
            .fill(theme.bg_card())
            .stroke(egui::Stroke::new(1.0_f32, theme.group_accent()))
            .corner_radius(egui::CornerRadius::same(theme.border_radius as u8))
            .inner_margin(theme.spacing_sm)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width().min(360.0));
                let name = shown_name(inv);
                let head = if mine { tf("chat.invite.sent", &[("group", &name)]) } else { tf("chat.invite.received", &[("name", &sender_name), ("group", &name)]) };
                ui.add(egui::Label::new(RichText::new(head).size(theme.font_size_body).color(theme.text_primary())).wrap());
                if mine {
                    return;
                }
                ui.add_space(theme.spacing_xs);
                if joined {
                    ui.label(RichText::new(t("chat.invite.joined")).size(theme.font_size_small).color(theme.success()));
                } else if widgets::Button::primary(t("chat.invite.join")).hint("chat.invite.join_hint").show(ui, theme) {
                    join = true;
                }
            });
    });
    join
}

/// Join `inv`'s group (Join's tap), saying how it went.
pub(crate) fn join(ctx: &egui::Context, state: &mut GuiState, inv: &Invite) {
    state.chat.join_group_status.clear();
    state.chat.join_group_result = None;
    super::super::join_group_with_ticket(state, &inv.ticket);
    let now = ctx.input(|i| i.time);
    if let Some(name) = state.chat.join_group_result.take() {
        state.toast(tf("chat.invite.joined_toast", &[("group", &name)]), crate::gui::ToastKind::Success, now);
    } else if !state.chat.join_group_status.is_empty() {
        let why = std::mem::take(&mut state.chat.join_group_status);
        state.toast(why, crate::gui::ToastKind::Error, now);
    }
}
