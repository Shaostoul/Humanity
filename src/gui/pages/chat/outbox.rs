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
//! A message waiting reads "Waiting to send", or "Sends by itself in 42 s" while connected; one on its way "Sending..."; one the server has shows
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

/// What waits and what is on its way (`GuiState.chat.chat_outbox`). The direct messages themselves
/// wait in the DM store; this holds which of them went on the connection now open.
#[derive(Debug, Default)]
pub struct ChatOutbox {
    /// Room lines written while not connected, oldest first. Memory only (the module's words).
    pub(crate) lines: Vec<WaitingLine>,
    /// The direct messages sent on this connection whose answer has not come: (ref, peer, ts).
    pub(crate) went: Vec<(String, String, u64)>,
    /// The room line on its way and when it went: the next waits for its answer (one at a time).
    pub(crate) line_out: Option<(WaitingLine, Instant)>,
    /// When the next room line may go: the relay's pace ([`line_gap`]).
    pub(crate) next_line_at: Option<Instant>,
    /// Until when room lines go at the new-account pace, learned from a `too_fast` answer.
    pub(crate) slow_until: Option<Instant>,
}

/// THE RELAY'S PACE FOR ROOM LINES (2026-11-30 review, finding 1: lines that waited all went in
/// one frame and every one after the first came back "too fast"). The relay lets a line through
/// once at least `FIB_DELAYS[0]` (1) whole seconds have passed since the sender's last, counting
/// whole seconds, and a line sent later than its wait starts the Fibonacci steps again
/// (relay/handlers/chat_rate.rs `take`), so a line every 2 whole seconds, plus a margin, never
/// climbs the steps. An account under `NEW_ACCOUNT_WINDOW_SECS` (10 minutes) waits
/// `NEW_ACCOUNT_DELAY_SECS` (5), so 6 whole seconds; the app learns that from the relay's
/// `too_fast` answer to a waiting line, which puts the line back first to go again.
fn line_gap(slow: bool) -> std::time::Duration {
    use crate::relay::relay::{FIB_DELAYS, NEW_ACCOUNT_DELAY_SECS};
    let whole = if slow { NEW_ACCOUNT_DELAY_SECS } else { FIB_DELAYS[0] };
    std::time::Duration::from_secs(whole + 1) + std::time::Duration::from_millis(200)
}

fn connected(gs: &GuiState) -> bool {
    gs.chat.ws_client.as_ref().is_some_and(|c| c.is_connected())
}

/// When [`pump`] next has room-line work that only time brings: the line on its way counted as
/// unanswered, or the relay's gap before the next waiting line. None while no line waits. For a
/// program that sleeps between events (the base service, piece 1d); an echo or a reconnect is a
/// frame, which wakes it anyway.
pub(crate) fn next_due(gs: &GuiState) -> Option<Instant> {
    let o = &gs.chat.chat_outbox;
    if let Some((_, at)) = o.line_out.as_ref() {
        return Some(*at + std::time::Duration::from_millis(super::line_limit::UNCONFIRMED_AFTER_MS));
    }
    if o.lines.is_empty() {
        return None;
    }
    o.next_line_at
}

/// The server a room line goes to, in one form whatever wrote it (`https://host`, `wss://host/ws`):
/// the one the socket dials, else the address in Settings (2026-11-30 review: the address field
/// can hold one being typed).
fn dialled(gs: &GuiState) -> String {
    let url = gs.chat.ws_client.as_ref().map(|c| c.server_url().to_string()).unwrap_or_else(|| gs.servers.server_url.clone());
    let u = url.trim().to_ascii_lowercase();
    let u = ["https://", "http://", "wss://", "ws://"].iter().find_map(|p| u.strip_prefix(p)).unwrap_or(&u);
    let u = u.trim_end_matches('/');
    u.strip_suffix("/ws").unwrap_or(u).to_string()
}

/// May a room line the person writes now go at once: signed in, nothing of theirs waiting or on its
/// way to this server, and the relay's pace kept? Otherwise it waits in the outbox, behind the rest.
pub(crate) fn line_may_go_now(gs: &GuiState, now: Instant) -> bool {
    let here = dialled(gs);
    connected(gs)
        && gs.chat.ws_identified
        && gs.chat.chat_outbox.line_out.is_none()
        && !gs.chat.chat_outbox.lines.iter().any(|l| l.server == here)
        && gs.chat.chat_outbox.next_line_at.is_none_or(|t| now >= t)
}

/// A room line goes at once (chat.rs), and stays at hand until it is answered: one that came too soon goes again.
pub(crate) fn send_line(gs: &mut GuiState, channel: &str, ts: u64, frame: String, now: Instant) {
    let line = WaitingLine { server: dialled(gs), channel: channel.to_string(), ts, frame };
    go(gs, line, now);
}

fn go(gs: &mut GuiState, line: WaitingLine, now: Instant) {
    if let Some(c) = gs.chat.ws_client.as_ref() {
        c.send(&line.frame);
    }
    line_went_now(gs, now);
    gs.chat.chat_outbox.line_out = Some((line, now));
}

/// The relay counts a line of mine at `now`: the next keeps its pace after it.
pub(crate) fn line_went_now(gs: &mut GuiState, now: Instant) {
    let slow = gs.chat.chat_outbox.slow_until.is_some_and(|u| now < u);
    gs.chat.chat_outbox.next_line_at = Some(now + line_gap(slow));
}

/// The relay takes one of my room lines in `wait_s` seconds (line_limit.rs `on_refused`, first): it came faster than the
/// relay's pace (`too_fast`), or in a brand-new account's first minute (`new_account_wait`). True when it was the line on
/// its way: it goes back first and goes again then, and its row counts the seconds down. So nobody reads "Not sent" for
/// a line that only came too soon (BUG-NEW). A second more than named: the relay counts whole seconds, and a line
/// later than its wait starts the pace anew (chat_rate.rs `take`).
pub(crate) fn on_line_refused(gs: &mut GuiState, ts: u64, reason: &str, wait_s: u64, now: Instant) -> bool {
    let Some((line, at)) = gs.chat.chat_outbox.line_out.take_if(|(l, _)| l.ts == ts) else { return false };
    if reason == "too_fast" {
        gs.chat.chat_outbox.slow_until = Some(at + std::time::Duration::from_secs(crate::relay::relay::NEW_ACCOUNT_WINDOW_SECS));
    }
    gs.chat.chat_outbox.next_line_at = Some(now + std::time::Duration::from_secs(wait_s + 1));
    gs.chat.chat_outbox.lines.insert(0, line);
    say_when(gs, now);
    true
}

/// How a line of mine that did not go at once stands: it goes by itself in so many seconds, or when connected again.
pub(crate) fn waits(gs: &GuiState, ts: u64, now: Instant) -> LineSend {
    let here = dialled(gs);
    let before = gs.chat.chat_outbox.lines.iter().filter(|l| l.server == here).position(|l| l.ts == ts);
    let Some(before) = before.filter(|_| connected(gs) && gs.chat.ws_identified) else { return LineSend::Waiting };
    let slow = gs.chat.chat_outbox.slow_until.is_some_and(|u| now < u);
    let first = gs.chat.chat_outbox.next_line_at.map_or(std::time::Duration::ZERO, |t| t.saturating_duration_since(now));
    LineSend::GoesAt(super::line_limit::now_ms() + (first + line_gap(slow) * before as u32).as_millis() as u64)
}

/// Every waiting line's row says when it goes: one was put back, one went, or the connection came or went.
fn say_when(gs: &mut GuiState, now: Instant) {
    for (channel, ts) in gs.chat.chat_outbox.lines.iter().map(|l| (l.channel.clone(), l.ts)).collect::<Vec<_>>() {
        let to = waits(gs, ts, now);
        set_row(gs, &channel, ts, to);
    }
}

/// Send the next room line that waits, if the one before it was answered and the pace allows.
fn pump_lines(gs: &mut GuiState, now: Instant) {
    if let Some((line, at)) = gs.chat.chat_outbox.line_out.as_ref() {
        let me = gs.profile.profile_public_key.as_str();
        let state = gs.chat.chat_messages.iter().find(|m| m.channel == line.channel && m.sender_key == me && m.timestamp_ms == line.ts).map(|m| &m.send_state);
        let unanswered = std::time::Duration::from_millis(super::line_limit::UNCONFIRMED_AFTER_MS);
        if state == Some(&LineSend::Sending) && now.saturating_duration_since(*at) < unanswered {
            return; // its echo or its refusal has not come
        }
        gs.chat.chat_outbox.line_out = None;
    }
    if gs.chat.chat_outbox.next_line_at.is_some_and(|t| now < t) {
        return;
    }
    let here = dialled(gs);
    let Some(i) = gs.chat.chat_outbox.lines.iter().position(|l| l.server == here) else { return };
    let line = gs.chat.chat_outbox.lines.remove(i);
    set_row(gs, &line.channel, line.ts, LineSend::Sending);
    go(gs, line, now);
    say_when(gs, now);
}

/// The state of the row of `channel` written at `ts` by me, wherever it is listed.
fn set_row(gs: &mut GuiState, channel: &str, ts: u64, to: LineSend) {
    let me = gs.profile.profile_public_key.clone();
    if let Some(m) = gs.chat.chat_messages.iter_mut().find(|m| m.channel == channel && m.sender_key == me && m.timestamp_ms == ts) {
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
    let at = crate::engine::block::date_for(gs, peer);
    let Some(store) = gs.chat.dm_store.as_mut() else { return false };
    store.insert(inner);
    store.mark_read(peer, inner.ts);
    store.keep_outgoing(OutboxDm { reference, peer: peer.to_string(), ts: inner.ts, to_them: put.to_string(), to_me: to_me.to_string(), at });
    store.save();
    true
}

/// Keep a room line written while not connected (memory only).
pub(crate) fn keep_line(gs: &mut GuiState, channel: &str, ts: u64, frame: String) {
    let server = dialled(gs);
    gs.chat.chat_outbox.lines.push(WaitingLine { server, channel: channel.to_string(), ts, frame });
}

/// How a direct message of mine stands, for its row: waiting, on its way, refused, or with the
/// server. (`went`: on its way on this connection.)
pub(crate) fn dm_state(gs: &GuiState, peer: &str, ts: u64) -> LineSend {
    let Some(store) = gs.chat.dm_store.as_ref() else { return LineSend::Posted };
    if store.waiting_to_send(peer, ts) {
        if gs.chat.chat_outbox.went.iter().any(|(_, p, t)| p == peer && *t == ts) {
            return LineSend::Sending;
        }
        return LineSend::Waiting;
    }
    match store.not_sent_reason(peer, ts) {
        Some(reason) => LineSend::NotSent { reason: format!("dm_{reason}"), limit: None },
        None => LineSend::Posted,
    }
}

/// Send what waits (every frame; cheap when nothing does). Nothing goes before the socket has
/// signed in: the relay drops every frame but the identify until then (relay.rs), so a put sent
/// earlier would be counted as on its way and never answered (2026-11-30 review, finding 2).
/// `pressed`: the person just pressed Send, so waiting direct messages need not wait for this
/// connection's mailbox to be read; they still keep the relay's pace (finding 4: pressing Send
/// once sent every waiting message at once and the relay refused the ones over its burst).
pub(crate) fn pump(gs: &mut GuiState, now: Instant, pressed: bool) {
    drop_blocked(gs);
    if !connected(gs) || !gs.chat.ws_identified {
        // What went on a connection that is gone goes again on the next signed-in one.
        unanswered(gs);
        // A room line on its way stays as it went: the relay may have posted it, and a room has no
        // answer to tell (its row says "not confirmed" after a while, line_limit.rs).
        gs.chat.chat_outbox.line_out = None;
        say_when(gs, now);
        return;
    }
    pump_lines(gs, now);
    // Direct messages once this connection's mailbox was read (as every background put waits,
    // engine/dm.rs `mailbox_read`), or when the person pressed Send; always at the pace.
    if !(pressed || crate::engine::dm::mailbox_read(gs)) || gs.chat.dm_store.as_ref().is_some_and(|s| s.outbox().is_empty()) || !crate::engine::dm::ensure_dm_store(gs) {
        return;
    }
    let waiting: Vec<OutboxDm> = gs.chat.dm_store.as_ref().map(|s| s.outbox().to_vec()).unwrap_or_default();
    for e in waiting {
        if gs.chat.chat_outbox.went.iter().any(|(r, _, _)| *r == e.reference) {
            continue; // on its way on this connection: once
        }
        let puts = crate::net::put_pacer::PUTS_PER_CONTROL;
        if !gs.chat.pass_pacer.has(puts, now) {
            break; // the rest keep their order and go as the budget refills (this runs every frame)
        }
        gs.chat.pass_pacer.spend(puts, now);
        if let Some(c) = gs.chat.ws_client.as_ref() {
            c.send(&e.to_me);
            c.send(&e.to_them);
        }
        gs.chat.chat_outbox.went.push((e.reference.clone(), e.peer.clone(), e.ts));
        set_row(gs, &format!("dm:{}", e.peer), e.ts, LineSend::Sending);
    }
}

/// Nothing that waited for somebody goes to them once I blocked them, unblocked since or not (section 10d
/// of docs/design/blocking-and-safe-mode.md): it reads "Not sent" with why. One on its way when I did
/// has gone; without an answer it waits again, and is dropped then.
fn drop_blocked(gs: &mut GuiState) {
    let waits = |e: &&OutboxDm| !gs.chat.chat_outbox.went.iter().any(|(r, _, _)| *r == e.reference);
    let ended = |e: &&OutboxDm| waits(e) && crate::engine::block::blocked_since(gs, &e.peer, e.at);
    let gone: Vec<OutboxDm> = gs.chat.dm_store.iter().flat_map(|s| s.outbox()).filter(ended).cloned().collect();
    let Some(store) = gs.chat.dm_store.as_mut().filter(|_| !gone.is_empty()) else { return };
    for e in &gone {
        store.take_outgoing(&e.reference);
        store.mark_not_sent(&e.peer, e.ts, "blocked");
    }
    store.save();
    for e in gone {
        set_row(gs, &format!("dm:{}", e.peer), e.ts, LineSend::NotSent { reason: "dm_blocked".into(), limit: None });
    }
}

/// Every direct message on its way counts as unanswered and waits to go again: its connection
/// closed (`pump`), or the relay said this socket skipped frames, an answer perhaps among them
/// (`resync`, BUG-466, engine/put_answer.rs `unanswered_now`). It goes again with the same ref; the recipient's app
/// keeps it once whatever number of copies arrive.
pub(crate) fn unanswered(gs: &mut GuiState) {
    for (_, peer, ts) in std::mem::take(&mut gs.chat.chat_outbox.went) {
        set_row(gs, &format!("dm:{peer}"), ts, LineSend::Waiting);
    }
}

/// The relay's answer to a direct message's put (engine/put_answer.rs `on_frame`, first). True when
/// it answered one of ours: taken, its mark shows; refused, "Not sent" with why, kept so.
pub(crate) fn on_answer(gs: &mut GuiState, answer: &Answer) -> bool {
    let Some(store) = gs.chat.dm_store.as_mut() else { return false };
    // Refused for the relay's pace: it stays where it is in the outbox and goes again as the pace
    // allows (put_answer.rs slowed the pace already), never "Not sent" (2026-11-30 review, finding 4).
    if let Answer::Refused(r, reason) = answer {
        if reason == "rate" {
            let Some(e) = store.outbox().iter().find(|e| e.reference == *r).cloned() else { return false };
            gs.chat.chat_outbox.went.retain(|(x, _, _)| x != r);
            set_row(gs, &format!("dm:{}", e.peer), e.ts, LineSend::Waiting);
            return true;
        }
    }
    let Some(e) = store.take_outgoing(answer.reference()) else { return false };
    gs.chat.chat_outbox.went.retain(|(r, _, _)| r != answer.reference());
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
    msg.send_state == LineSend::Posted && may_show_mark(msg, me)
}

/// Is this a message the mark is for, now or once the server has it?
fn may_show_mark(msg: &crate::gui::ChatMessage, me: &str) -> bool {
    !me.is_empty() && msg.sender_key == me && msg.timestamp_ms > 0 && (msg.channel.starts_with("dm:") || super::line_limit::measured(&msg.channel))
}

/// The room a line keeps for the mark, between the name and the time: until BUG-767 it kept none, and
/// the mark lay over the name's last letter. A message still on its way keeps it too, so its words do not
/// move when the server answers.
pub(crate) fn mark_room(theme: &Theme, msg: &crate::gui::ChatMessage, me: &str) -> f32 {
    if may_show_mark(msg, me) { theme.font_size_small * 1.2 } else { 0.0 }
}

/// The glyph of the sent mark (one the app's font draws; icon_glyph_lint).
pub(crate) const MARK: &str = "\u{2713}";

/// The sent mark, in the green of what went well (2026-12-25: grey, it read as somebody being verified), just
/// left of the message's time (`pill`, the rect it is drawn in), in the room the line kept for it
/// ([`mark_room`]), with its words for a screen reader and its hint, by key.
pub(crate) fn draw_mark(ui: &mut egui::Ui, theme: &Theme, pill: Rect, id: egui::Id) {
    use crate::gui::widgets::hint::Hint;
    let size = theme.font_size_small;
    let rect = Rect::from_center_size(egui::pos2(pill.left() - size * 0.6, pill.center().y), egui::vec2(size * 1.2, size * 1.2));
    let words = humanity_core::i18n::t("chat.sent_mark");
    let resp = ui.interact(rect, id, egui::Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words));
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, MARK, egui::FontId::proportional(size), theme.success());
    let _ = resp.hint("chat.sent_mark_hint");
}

#[cfg(test)]
#[path = "outbox_tests.rs"]
mod tests;
