//! The server's answers to the `dm_put`s that change friendship state (section 10l of
//! docs/design/blocking-and-safe-mode.md, "A pass counts as given only once the server took it",
//! 2026-10-10): `dm_put_ok` and `dm_put_refused`, and the 30-second silence that counts as a
//! refusal. The sends themselves go out through engine/dm.rs `send_held`; what is held is
//! net/put_answers.rs.
//!
//! - `dm_put_ok`: the pass is recorded as given, the passes a re-issue replaces are withdrawn, and
//!   so is any older pass to them whose answer never came; our self-copy goes out (our other
//!   devices learn of it only now, so they never adopt a pass the server had not taken). Every
//!   pass's self-copy waits for this, with no exception (10n N5).
//! - `dm_put_refused`: never stored, so nothing is recorded or withdrawn and it is forgotten. The
//!   friend stays owed a pass, and the next sweep sends one carrying the same choice (the choice
//!   lives apart from the record, net/dm_store.rs `choices`, so it is untouched).
//! - No answer in 30 seconds: the same, except that the pass stays on the store's list of passes
//!   never answered ("perhaps given"), because the server may have stored it after its answer was
//!   lost; it never counts as given, and is withdrawn by Unfollow, by Block, by a tick taken away,
//!   and by the next pass to that friend the server does take.
//! - `resync` (BUG-466): the relay skipped frames this socket fell behind on, an answer perhaps
//!   among them, so every send waiting for one counts as unanswered at once ([`unanswered_now`]).
//!
//! One pass put per friend is on its way at a time: the sweep, a re-issue and a new pass all
//! leave a friend alone while one waits for its answer.
//!
//! A contact request's pass is settled the same way, and only once it is taken do we follow them
//! (10m R1); one not taken also puts the conversation's notice back to saying the next message
//! sends one, and that the server did not confirm it. A pass refused for the friend's own settings
//! (`reach`) is not sent again on its own this run (10m R7). Once a pass to someone is settled
//! without being taken, a contact request the person's own Follow asked for and that waited for it
//! goes now (engine/reach.rs `ask_by_itself`, 2026-12-20): Follow back sends a pass beside its
//! follow notice, and both are refused together.
//!
//! The message pump (frame_ws_poll.rs) reaches this file through one call in its catch-all chain,
//! `on_frame`; it sits at its file-size budget.

use crate::gui::GuiState;
use crate::net::put_answers::{Answer, Held, PendingPut};

/// What the conversation's notice says when the server did not confirm a contact request to
/// `name` (refused for a reason other than their settings, or no answer): the request may not have
/// arrived, and the next message to them sends it again (engine/reach.rs `ask_by_itself`).
pub(crate) fn request_not_confirmed(name: &str) -> String {
    humanity_core::i18n::tf("chat.reach.request_not_confirmed", &[("name", &name)])
}

/// `dm_put_ok` / `dm_put_refused` from the relay. True when the frame was one of them (handled
/// here, even when its send was already settled), so the pump logs nothing for it.
pub(crate) fn on_frame(gs: &mut GuiState, frame: &serde_json::Value) -> bool {
    let Some(answer) = Answer::read(frame) else { return false };
    // A door note's answer states the door bytes this key spent today, every device of it together:
    // the organisation door's reserve is reckoned from it (BUG-504).
    if matches!(&answer, Answer::Taken(_)) {
        crate::engine::org_door::spent_at_relay(gs, frame);
    }
    // Refused for the relay's rate: every background put (and the outbox) slows to the pace the
    // relay holds this account to (net/put_pacer.rs `slow_down`, 2026-11-30 review, finding 4):
    // one put to others per NEW_ACCOUNT_DELAY_SECS (5) for an account under ten minutes old
    // (relay/handlers/dm_rate.rs), each message two of the pacer's puts (only the recipient's is
    // counted there), with half a second of margin (one message every 5.5 s), for the relay's
    // new-account window.
    if matches!(&answer, Answer::Refused(_, reason) if reason == "rate") {
        use crate::relay::relay::{NEW_ACCOUNT_DELAY_SECS, NEW_ACCOUNT_WINDOW_SECS};
        let per_sec = f64::from(crate::net::put_pacer::PUTS_PER_CONTROL) / (NEW_ACCOUNT_DELAY_SECS as f64 + 0.5);
        gs.chat.pass_pacer.slow_down(per_sec, std::time::Duration::from_secs(NEW_ACCOUNT_WINDOW_SECS));
    }
    // A household permit's send (ship homes 5b) is held apart from the passes' and settled there.
    if crate::engine::household::on_answer(gs, &answer) {
        return true;
    }
    // A direct message the person wrote (the chat's outbox, 2026-11-30): its sent mark, or why not.
    if crate::gui::pages::chat::outbox::on_answer(gs, &answer) {
        return true;
    }
    // An organisation note (rung 2): settled there.
    if crate::engine::org_mail::on_answer(gs, &answer) {
        return true;
    }
    // An answer after the 30 seconds finds nothing: that send already counts as not taken, and
    // the pass it carried stays among the unanswered, to be withdrawn with the others.
    let Some(put) = gs.chat.pending_puts.take(answer.reference()) else { return true };
    match answer {
        Answer::Taken(_) => taken(gs, put),
        Answer::Refused(_, reason) => not_taken(gs, put, Some(&reason)),
    }
    true
}

/// `resync` (BUG-466, 2026-12-08; engine/mailbox.rs `on_resync`, which also fetches the mailbox
/// again): this socket fell behind the relay's broadcast channel and the relay skipped what it
/// missed (relay.rs `recv_skipping_lag`), a `dm_put_ok` / `dm_put_refused` perhaps among it. So
/// every send still waiting for an answer counts as unanswered now, as 30 seconds of silence would
/// make it: a pass or a household permit is not taken ([`expire`]), a direct message the person
/// wrote goes again (the outbox's rule for a closed connection; the recipient keeps it once), and
/// an organisation note goes back in the queue (a log keeps an object once). Nothing goes that the
/// person did not send already.
pub(crate) fn unanswered_now(gs: &mut GuiState) {
    expire(gs, std::time::Instant::now() + crate::net::put_answers::ANSWER_WAIT);
    crate::gui::pages::chat::outbox::unanswered(gs);
    crate::engine::org_mail::unanswered(gs);
}

/// Sends that have waited 30 seconds: not taken (engine/dm.rs `pace_owed_passes`, every frame).
/// A household permit's too (ship homes 5b): its row says unconfirmed.
pub(crate) fn expire(gs: &mut GuiState, now: std::time::Instant) {
    crate::engine::household::expire(gs, now);
    for put in gs.chat.pending_puts.expired(now) {
        not_taken(gs, put, None);
    }
}

/// The server took it: record the pass, withdraw what a re-issue replaces and any older pass to
/// them whose answer never came, send our self-copy.
fn taken(gs: &mut GuiState, put: PendingPut) {
    let on_its_way = gs.chat.pending_puts.serials_to(&put.peer);
    let Some(store) = gs.chat.dm_store.as_mut() else { return };
    let serial = put.pass.serial.clone();
    // False when it was withdrawn while on its way (a tick taken away, an unfollow, a block, our
    // other device's re-issue): it is not brought back as given, and nobody else hears of it.
    let recorded = store.pass_taken(&put.peer, &serial);
    if recorded {
        if put.held == (Held::Pass { reissue: true }) {
            store.withdraw_passes_to_except(&put.peer, |p| p.serial == serial);
        }
        // A contact request counts as following them only now that the server took it (10m R1,
        // as on the web's `contactRequestAnswered`): refused or unanswered, we follow no one.
        if put.held == Held::Request {
            store.follow(&put.peer, put.pass.at);
        }
        // An older pass whose answer was lost may be standing with them too: the server may
        // have stored it. They hold this one now, so that one goes.
        store.withdraw_unanswered_to_except(&put.peer, |p| on_its_way.contains(&p.serial));
    }
    store.save();
    // A tick changed again while this one was on its way, or it was withdrawn on the way: the
    // sweep runs again at the server's pace (engine/dm.rs `pace_owed_passes`).
    let behind = store.owed_passes().contains(&put.peer);
    if behind {
        gs.chat.pass_pacer.held = true;
    }
    if !recorded {
        return;
    }
    if let Some(client) = gs.chat.ws_client.as_ref().filter(|c| c.is_connected()) {
        client.send(&put.self_copy.to_string());
    }
    crate::engine::dm::send_pending_withdrawals(gs);
    crate::engine::dm::refresh_social_mirrors(gs);
}

/// Refused (`reason`), or no answer at all (None): nothing recorded, nothing withdrawn, and the
/// friend still owed a pass. A refused pass was never stored and is forgotten; an unanswered one
/// stays among the unanswered.
fn not_taken(gs: &mut GuiState, put: PendingPut, reason: Option<&str>) {
    if reason.is_some() {
        if let Some(store) = gs.chat.dm_store.as_mut() {
            store.pass_refused(&put.peer, &put.pass.serial);
            store.save();
        }
    }
    // A pass their own settings turned away (10m R7) would be turned away again: it is not sent
    // on its own again this run (engine/dm.rs `left_alone`). The conversation's notice
    // (`reach_refused`) says so once; resending used to repeat it on every member list.
    if reason == Some("reach") && matches!(put.held, Held::Pass { .. }) {
        gs.chat.reach.pass_refused.insert(put.peer.clone());
    }
    let sent_line = gs.chat.reach.refused.get(&put.peer) == Some(&crate::net::reach::Refusal::RequestSent);
    // Turned away by their settings: `reach_refused` says so in the conversation already.
    if put.held == Held::Request && reason != Some("reach") && sent_line {
        gs.chat.reach.refused.insert(put.peer.clone(), crate::net::reach::Refusal::Refused);
        gs.chat.reach.status = request_not_confirmed(&crate::engine::dm::dm_display_name(gs, &put.peer));
    }
    // Nothing to them is on its way now: a contact request the person's own Follow asked for, held
    // back while this waited (R6), goes (engine/reach.rs `ask_by_itself`; nothing unless asked).
    crate::engine::reach::ask_by_itself(gs, &put.peer);
}

#[cfg(test)]
#[path = "put_answer_tests.rs"]
pub(crate) mod tests;
