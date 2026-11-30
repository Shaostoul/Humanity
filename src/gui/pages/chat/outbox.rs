//! The chat's outbox and its sent mark (2026-11-30, docs/design/chat-data-saving.md; gap C8 of
//! docs/design/mobile-pilot.md). On prepaid data the connection comes and goes; a message written
//! while it is gone is kept and sent when it returns, in the order written, once each, and a quiet
//! mark says when the server has a message.
//!
//! A DIRECT MESSAGE is sealed the moment Send is pressed (engine/dm.rs, chat.rs `build_dm_puts`:
//! the recipient's copy sealed to their checked key card, my copy sealed to my own key) and those
//! two sealed `dm_put` frames wait in the device's DM store (net/dm_store.rs `OutboxDm`), whose file
//! is itself encrypted with a key from the recovery phrase. So what waits on disk is only ever the
//! sealed form, and it survives the app being closed (a phone ends a backgrounded app whenever it
//! likes; a village person may top up their data the next day). The words themselves were already
//! kept in that store as the conversation's history, as every sent DM's are. The recipient's copy
//! carries a `ref`; the relay answers `dm_put_ok` once it is in their mailbox (relay
//! handlers/dm_answer.rs), which is the sent mark, or `dm_put_refused` with a reason word, which
//! is "Not sent" with that reason. One that went on a connection that closed before its answer
//! goes again on the next connection; the recipient's app keeps a message once whatever number of
//! copies arrive (it drops a repeat by the message's own signature, net/dm_store.rs `insert`).
//!
//! A ROOM LINE is not sealed (a room is public), and no unsealed message is ever written to disk,
//! so a room line waits only while the app runs ([`ChatOutbox::lines`]), signed when it was
//! written. It goes once the socket has signed in again; the server's copy coming back is its mark
//! (chat/line_limit.rs `confirm`).
//!
//! A message waiting reads "Waiting to send"; one on its way "Sending..."; one the server has shows
//! the mark ([`draw_mark`]); one refused "Not sent" with why, and "Edit and send again".
//!
//! Every frame: [`pump`] (frame_ws_poll.rs). The relay's answers: [`on_answer`] (engine/
//! put_answer.rs `on_frame`, first). No read marks: whether the other person read it is theirs to
//! tell (docs/design/mobile-pilot.md, question 7).

use std::time::Instant;

use egui::Rect;

use super::line_limit::LineSend;
use crate::gui::theme::Theme;
use crate::gui::GuiState;
use crate::net::dm_store::OutboxDm;
use crate::net::put_answers::Answer;

/// A room line written while not connected: its signed `chat` frame, ready to go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WaitingLine {
    /// The server it was written on (normalized): it goes only there.
    pub server: String,
    /// Its view (the message list's channel) and its timestamp, which find its row.
    pub channel: String,
    pub ts: u64,
    pub frame: String,
}

/// What waits and what is on its way (`GuiState::chat_outbox`). The direct messages themselves
/// wait in the DM store; this holds which of them went on the connection now open.
#[derive(Debug, Default)]
pub struct ChatOutbox {
    /// Room lines written while not connected, oldest first. Memory only (the module's words).
    pub(crate) lines: Vec<WaitingLine>,
    /// The direct messages sent on this connection whose answer has not come: (ref, peer, ts).
    pub(crate) went: Vec<(String, String, u64)>,
}

fn connected(gs: &GuiState) -> bool {
    gs.ws_client.as_ref().is_some_and(|c| c.is_connected())
}

/// The state of the row of `channel` written at `ts` by me, wherever it is listed.
fn set_row(gs: &mut GuiState, channel: &str, ts: u64, to: LineSend) {
    let me = gs.profile_public_key.clone();
    if let Some(m) = gs.chat_messages.iter_mut().find(|m| m.channel == channel && m.sender_key == me && m.timestamp_ms == ts) {
        m.send_state = to;
    }
}

/// Keep a sealed direct message to `peer`: its words in the conversation's history (`inner`), its
/// two sealed puts in the outbox, the recipient's carrying a fresh `ref`. Saved at once. False (and
/// nothing kept) when there is no DM store or no ref can be made.
pub(crate) fn keep_dm(gs: &mut GuiState, peer: &str, to_them: &str, to_me: &str, inner: &crate::net::dm_pq::DmInner) -> bool {
    let Some(reference) = crate::net::put_answers::new_ref() else { return false };
    let Ok(mut put) = serde_json::from_str::<serde_json::Value>(to_them) else { return false };
    put["ref"] = serde_json::Value::String(reference.clone());
    if !crate::engine::dm::ensure_dm_store(gs) {
        return false;
    }
    let Some(store) = gs.dm_store.as_mut() else { return false };
    store.insert(inner);
    store.mark_read(peer, inner.ts);
    store.keep_outgoing(OutboxDm { reference, peer: peer.to_string(), ts: inner.ts, to_them: put.to_string(), to_me: to_me.to_string() });
    store.save();
    true
}

/// Keep a room line written while not connected (memory only).
pub(crate) fn keep_line(gs: &mut GuiState, channel: &str, ts: u64, frame: String) {
    let server = super::norm_server_url(&gs.server_url);
    gs.chat_outbox.lines.push(WaitingLine { server, channel: channel.to_string(), ts, frame });
}

/// How a direct message of mine stands, for its row: waiting, on its way, refused, or with the
/// server. (`went`: on its way on this connection.)
pub(crate) fn dm_state(gs: &GuiState, peer: &str, ts: u64) -> LineSend {
    let Some(store) = gs.dm_store.as_ref() else { return LineSend::Posted };
    if store.waiting_to_send(peer, ts) {
        if gs.chat_outbox.went.iter().any(|(_, p, t)| p == peer && *t == ts) {
            return LineSend::Sending;
        }
        return LineSend::Waiting;
    }
    match store.not_sent_reason(peer, ts) {
        Some(reason) => LineSend::NotSent { reason: format!("dm_{reason}"), limit: None },
        None => LineSend::Posted,
    }
}

/// Send what waits (every frame; cheap when nothing does). `pressed`: the person just pressed Send,
/// so the queue goes now rather than at the background pace (their message must not wait behind
/// the pace, and the ones written before it go first, in order).
pub(crate) fn pump(gs: &mut GuiState, now: Instant, pressed: bool) {
    if !connected(gs) {
        // What went on a connection that is gone goes again on the next one.
        for (_, peer, ts) in std::mem::take(&mut gs.chat_outbox.went) {
            set_row(gs, &format!("dm:{peer}"), ts, LineSend::Waiting);
        }
        return;
    }
    if gs.ws_identified && !gs.chat_outbox.lines.is_empty() {
        let here = super::norm_server_url(&gs.server_url);
        let (now_lines, later): (Vec<WaitingLine>, Vec<WaitingLine>) = std::mem::take(&mut gs.chat_outbox.lines).into_iter().partition(|l| l.server == here);
        gs.chat_outbox.lines = later;
        for line in now_lines {
            if let Some(c) = gs.ws_client.as_ref() {
                c.send(&line.frame);
            }
            set_row(gs, &line.channel, line.ts, LineSend::Sending);
        }
    }
    // Direct messages once this connection's mailbox was read (as every background put waits,
    // engine/dm.rs `mailbox_read`), or at once when the person pressed Send.
    if !(pressed || crate::engine::dm::mailbox_read(gs)) || !crate::engine::dm::ensure_dm_store(gs) {
        return;
    }
    let waiting: Vec<OutboxDm> = gs.dm_store.as_ref().map(|s| s.outbox().to_vec()).unwrap_or_default();
    for e in waiting {
        if gs.chat_outbox.went.iter().any(|(r, _, _)| *r == e.reference) {
            continue; // on its way on this connection: once
        }
        let puts = crate::net::put_pacer::PUTS_PER_CONTROL;
        if !pressed && !gs.pass_pacer.has(puts, now) {
            break; // the rest keep their order and go as the budget refills (this runs every frame)
        }
        gs.pass_pacer.spend(puts, now);
        if let Some(c) = gs.ws_client.as_ref() {
            c.send(&e.to_me);
            c.send(&e.to_them);
        }
        gs.chat_outbox.went.push((e.reference.clone(), e.peer.clone(), e.ts));
        set_row(gs, &format!("dm:{}", e.peer), e.ts, LineSend::Sending);
    }
}

/// The relay's answer to a direct message's put (engine/put_answer.rs `on_frame`, first). True when
/// it answered one of ours: taken, its mark shows; refused, "Not sent" with why, kept so.
pub(crate) fn on_answer(gs: &mut GuiState, answer: &Answer) -> bool {
    let Some(store) = gs.dm_store.as_mut() else { return false };
    let Some(e) = store.take_outgoing(answer.reference()) else { return false };
    gs.chat_outbox.went.retain(|(r, _, _)| r != answer.reference());
    let channel = format!("dm:{}", e.peer);
    let to = match answer {
        Answer::Taken(_) => LineSend::Posted,
        Answer::Refused(_, reason) => {
            store.mark_not_sent(&e.peer, e.ts, reason);
            log::info!("A direct message was refused by the server ({reason})");
            LineSend::NotSent { reason: format!("dm_{reason}"), limit: None }
        }
    };
    store.save();
    set_row(gs, &channel, e.ts, to);
    true
}

/// Does this message of mine show the sent mark: posted to a room or taken into a direct message's
/// mailbox? Never on the scratch pad (nothing leaves it) or a group's line (another way, not this).
pub(crate) fn shows_mark(msg: &crate::gui::ChatMessage, me: &str) -> bool {
    !me.is_empty()
        && msg.sender_key == me
        && msg.timestamp_ms > 0
        && msg.send_state == LineSend::Posted
        && (msg.channel.starts_with("dm:") || super::line_limit::measured(&msg.channel))
}

/// The glyph of the sent mark (one the app's font draws; icon_glyph_lint).
pub(crate) const MARK: &str = "\u{2713}";

/// The sent mark, quiet, just left of the message's time (`pill`, the rect the row keeps for it),
/// with its words for a screen reader and its hint, by key.
pub(crate) fn draw_mark(ui: &mut egui::Ui, theme: &Theme, pill: Rect, id: egui::Id) {
    use crate::gui::widgets::hint::Hint;
    let size = theme.font_size_small;
    let rect = Rect::from_center_size(egui::pos2(pill.left() - size * 0.8, pill.center().y), egui::vec2(size * 1.2, size * 1.2));
    let words = humanity_core::i18n::t("chat.sent_mark");
    let resp = ui.interact(rect, id, egui::Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, words));
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, MARK, egui::FontId::proportional(size), theme.text_muted());
    let _ = resp.hint("chat.sent_mark_hint");
}

#[cfg(test)]
#[path = "outbox_tests.rs"]
mod tests;
