//! The sealed-sender mailbox of the server we are on, page by page and live (10n N7 and 10o O1 of
//! docs/design/blocking-and-safe-mode.md, 2026-10-10): the `dm_fetch` that goes out once per
//! connection, its `dm_batch` pages, and a live `dm_new`. Moved out of engine/frame_ws_poll.rs so
//! each rule has a test with a recording socket; parked servers do the same in
//! engine/bg_connections.rs.
//!
//! WHY (10o O1). Every device signed in as a person receives every `dm_batch` page, because they
//! share one mailbox. Before 10o this app counted any last page as "my mailbox was read", so
//! another device's fetch started this one's pass sweep before this device had read its own mail;
//! and it moved its read position (the DM store's high-water mark) on any page and on any live DM,
//! so with a backlog over one page a live DM moved the position past rows never read, and the next
//! page was asked for from there. Now only pages carrying this connection's own ref count
//! (net/mailbox_fetch.rs), the next page starts from the last id of its own previous page, and a
//! live DM moves the position only once its own fetch is done.
//!
//! WHY (BUG-466, 2026-12-08). A socket that falls behind the relay's broadcast channel skips the
//! live DMs it missed. A live DM moved the position to its own number, so when row N was skipped
//! and N+1 came, N was never fetched. Now a live DM moves the position only when it is the very
//! next number; one past that fetches again from the read position (`fetch_again`).

use crate::gui::GuiState;
use crate::net::mailbox_fetch::{Live, Page};
use serde_json::Value;

/// Send this connection's mailbox fetch from the store's read position (the channel list arm,
/// which only arrives on a signed-in socket), with a fresh ref. True when it went out; the caller
/// asks once per connection (`dm_fetch.sent`).
pub(crate) fn begin_fetch(gs: &mut GuiState) -> bool {
    crate::engine::dm::ensure_dm_store(gs);
    let after_id = gs.chat.dm_store.as_ref().map(|s| s.high_water()).unwrap_or(0);
    let Some(client) = gs.chat.ws_client.as_ref().filter(|c| c.is_connected()) else { return false };
    let Some(frame) = gs.chat.dm_fetch.begin(after_id) else { return false };
    client.send(&frame.to_string());
    true
}

/// `resync` from the relay (BUG-466, the pump's arm in frame_ws_poll.rs): this socket fell behind
/// the relay's broadcast channel and what it missed was skipped, perhaps a live DM (the last one
/// too, which no later DM would reveal), a page of this connection's fetch, or a put's answer. The
/// mailbox is fetched again from the read position (`fetch_again`), and every send still waiting
/// for an answer counts as unanswered now (engine/put_answer.rs `unanswered_now`).
pub(crate) fn on_resync(gs: &mut GuiState) {
    fetch_again(gs);
    crate::engine::put_answer::unanswered_now(gs);
}

/// Fetch this connection's mailbox again from the store's read position, because a live DM
/// skipped numbers (BUG-466, `Live::Fetch`), or the relay said this socket skipped frames
/// (`on_resync`): rows never reached this connection. The mailbox stays counted as read if it was;
/// the fetch's pages (`on_batch`) bring every missing row, show it, and move the read position past
/// it. Nothing when the socket is down (the next connection fetches from the same read position),
/// before this connection began its fetch, or with no store open (`begin_fetch` opens it).
fn fetch_again(gs: &mut GuiState) {
    let Some(after_id) = gs.chat.dm_store.as_ref().map(|s| s.high_water()) else { return };
    let Some(client) = gs.chat.ws_client.as_ref().filter(|c| c.is_connected()) else { return };
    let Some(frame) = gs.chat.dm_fetch.again(after_id) else { return };
    client.send(&frame.to_string());
}

/// A `dm_batch` page. One carrying another ref, or none, is another of my devices' page (or a
/// stale one) and is ignored entirely: its rows come in this connection's own fetch. One of ours:
/// each envelope decrypted, verified and taken in (engine/dm.rs `ingest_dm`), the read position
/// moved to its last id, then the next page asked for from there, or, on the last page, the
/// mailbox counted read and the pass sweep that waited for it run (10n N7).
pub(crate) fn on_batch(gs: &mut GuiState, frame: &Value) {
    crate::engine::org_door::note_today(gs, frame); // the relay's day, whoever's page it is
    let Page::Own { last_id, next, read } = gs.chat.dm_fetch.page(frame) else { return };
    let mut ingested = 0usize;
    let mut dropped = 0usize;
    for m in frame.get("messages").and_then(Value::as_array).into_iter().flatten() {
        let raw = m.get("content").and_then(Value::as_str).unwrap_or("");
        if raw.is_empty() {
            continue;
        }
        // Door mail (organisation notes through a pass) never reaches chat (engine/org_door.rs).
        if crate::engine::org_door::door_item(gs, m) {
            continue;
        }
        match crate::engine::dm::open_verify_dm(raw, gs) {
            Ok(inner) => {
                if crate::engine::dm::ingest_dm(gs, &inner) {
                    ingested += 1;
                }
            }
            // Not ours, or tampered: skipped, but the read position still moves past it.
            Err(_) => dropped += 1,
        }
    }
    // What the page's organisation notes changed is written before the read position moves past
    // them (gui/orgs_store.rs: saved once per batch, BUG-494).
    gs.chat.orgs_page.flush_store();
    crate::engine::org_chat::drop_heard(gs); // a page's lines show as unread and ring nothing (rung 3g)
    crate::engine::dm::ensure_dm_store(gs);
    if let Some(store) = gs.chat.dm_store.as_mut() {
        store.set_high_water(last_id);
        store.save();
    }
    crate::engine::dm::rebuild_dm_sidebar(gs);
    // A DM conversation on screen is refreshed from the store, so fetched history appears in place.
    let active = gs.chat.chat_active_channel.clone();
    if let Some(peer) = active.strip_prefix("dm:") {
        crate::engine::dm::reload_dm_channel(gs, peer);
    }
    if ingested > 0 || dropped > 0 {
        log::info!("DM batch: {ingested} new message(s), {dropped} undecryptable envelope(s) skipped");
    }
    if let (Some(next), Some(client)) = (next, gs.chat.ws_client.as_ref().filter(|c| c.is_connected())) {
        client.send(&next.to_string());
    }
    if read {
        crate::engine::dm::on_mailbox_read(gs);
    }
}

/// A live `dm_new`: a sealed envelope with no sender on the wire, opened with our own key, only
/// its Dilithium-verified inner trusted, and taken in as usual. It moves the read position only
/// once this connection's own fetch is done (10o O1): before that the row may lie past rows the
/// fetch has not reached yet, and moving past it would skip them. (Its own fetch brings it again;
/// the store takes it once.) And only when it is the very next number (BUG-466): one past that
/// means rows between were skipped on the way, so it is shown at once and the mailbox is fetched
/// again from the read position (`fetch_again`), which brings the skipped rows; the live row,
/// fetched again too, is kept once. A message newly taken in is handed back as a notification
/// candidate (engine/notify.rs; the rule decides, a DM of my own included, which it never
/// notifies), and so is a sender newly listed under Requests (rung 2). A mailbox page
/// (`on_batch`) raises none.
pub(crate) fn on_new(gs: &mut GuiState, frame: &Value) -> Option<crate::notifications::Candidate> {
    let mail_id = frame.get("id").and_then(Value::as_i64).unwrap_or(0);
    let raw = frame.get("content").and_then(Value::as_str).unwrap_or("");
    if raw.is_empty() {
        return None;
    }
    // Door mail (engine/org_door.rs) is taken or dropped there, never shown, never a notification.
    let opened = if crate::engine::org_door::door_item(gs, frame) { None } else { Some(crate::engine::dm::open_verify_dm(raw, gs)) };
    let ding = match opened {
        None => None,
        Some(Ok(inner)) => {
            // A contact request (or a DM our own setting refused) is listed under Requests, never
            // stored as a message: the one newly listed by this live DM is a candidate (rung 2).
            crate::engine::dm::ensure_dm_store(gs);
            let listed_before = crate::engine::notify::requested(gs.chat.dm_store.as_ref(), &inner.from);
            let was_new = crate::engine::dm::ingest_dm(gs, &inner);
            let server = crate::gui::pages::chat::norm_server_url(&gs.servers.server_url);
            if was_new {
                Some(crate::engine::notify::dm(gs, &server, &inner))
            } else if !listed_before && crate::engine::notify::requested(gs.chat.dm_store.as_ref(), &inner.from) {
                Some(crate::engine::notify::contact_request(gs, &server, &inner.from))
            } else {
                None
            }
        }
        Some(Err(e)) => {
            // Not ours, tampered, or a spoofed sender: never shown. Once the fetch is done the
            // read position still moves past it, so a poison envelope cannot wedge every fetch.
            log::warn!("DM envelope {mail_id} dropped: {e}");
            None
        }
    };
    gs.chat.orgs_page.flush_store(); // an organisation note is kept before it counts as read
    crate::engine::dm::ensure_dm_store(gs);
    let live = gs.chat.dm_store.as_ref().map_or(Live::Hold, |s| gs.chat.dm_fetch.live(mail_id, s.high_water()));
    if let Some(store) = gs.chat.dm_store.as_mut() {
        if live == Live::Move {
            store.set_high_water(mail_id);
        }
        store.save();
    }
    if live == Live::Fetch {
        fetch_again(gs);
    }
    // A live organisation note's line or news (rung 3g, engine/org_chat.rs).
    let heard = crate::engine::org_chat::take_heard(gs);
    ding.or(heard)
}

// The two-device sequence of 10o O1 (another device's pages first, a live DM during a backlog), on
// the server we are on and on a parked one, is src/engine/crossing_tests/put_answer_parity.rs, which
// shares engine/put_answer_tests.rs's recording-socket app; so are BUG-466's skipped live DM, the
// day's first envelope and the duplicate. The ref and live-row rules alone, without a socket:
// net/mailbox_fetch.rs.
