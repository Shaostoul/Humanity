//! My own events between my own devices: the desktop's half that touches the app and the sockets
//! (organisations rung 3b, 2026-12-14, docs/design/organisations.md section 8c.6). They travel
//! exactly as my own tasks do (engine/mine_tasks.rs, docs/design/tasks.md sections 2 to 4); the
//! records, the merge, the note's text and its strict reader are gui/calendar_mine.rs, the page is
//! gui/pages/calendar.rs.
//!
//! - [`pump`] (every frame, engine/frame_ws_poll.rs): a change made on the Calendar (`Keep::
//!   save_event`, `Keep::delete`) marked its id unsent and kept it in the sealed file first; the
//!   next look sends the latest versions of every id waiting as notes to myself, one sealed DM from
//!   me to me in my own mailbox on every server I am connected to (`block::note_put_text`,
//!   `block::to_my_mailboxes`, the tasks' way), then clears the marks and saves. One try a change:
//!   with no server connected the ids wait in the file for [`flush`].
//! - [`flush`] (on every member list, beside the tasks' notes): what waited goes on the next
//!   connection, also what a crash or a closed app left waiting from an earlier run.
//! - [`screens_dm`]: THE arrival rule, on the server I am on (engine/dm.rs `ingest_dm`) and on a
//!   parked one (engine/bg_connections.rs `bg_screen`): a DM whose text starts with `[[hum:cal:v1]]`
//!   is never stored, listed, notified or shown as a message. One from me to me is merged into my
//!   events (my file read first if it was not); one from anyone else is dropped unread (anyone can
//!   seal mail to my key, only my seed signs as me).
//!
//! What travels is the events alone, with their deletion markers: the Calendar's ticks, the
//! reminder picked for each organisation's event and what rang stay on this device (8c.1, 8c.4).

use crate::gui::calendar_mine;
use humanity_protocol::calendar::Event;
use crate::gui::GuiState;
use crate::net::dm_pq::DmInner;

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Per frame: when a change was marked unsent since the last look, send what waits (once; see the
/// module's words). Nothing else, so a frame with no change costs one flag.
pub(crate) fn pump(gs: &mut GuiState) {
    if gs.tools.calendar.take_send_due() {
        send_kept(gs);
    }
}

/// On every member list (a connection, or a reconnection): my events are read if they were not, and
/// what waits goes out. What still cannot go waits for the next one.
pub(crate) fn flush(gs: &mut GuiState) {
    calendar_mine::sync(gs);
    send_kept(gs);
}

/// Send the latest versions of every id waiting, then clear the marks of what went and save.
fn send_kept(gs: &mut GuiState) {
    if !calendar_mine::ready(gs) || gs.tools.calendar.unsent().is_empty() {
        return;
    }
    let ids = gs.tools.calendar.unsent().to_vec();
    let records: Vec<Event> = ids.iter().filter_map(|id| gs.tools.calendar.record(id).cloned()).collect();
    if send(gs, &records) {
        gs.tools.calendar.sent(&ids);
        calendar_mine::save_if_changed(gs);
    }
}

/// The notes carrying `records`, to my own mailbox on every server I am connected to. False when
/// none is connected or the identity cannot seal (nothing, or not all of it, went), so the caller
/// keeps them; sending one again later is harmless (the merge).
fn send(gs: &GuiState, records: &[Event]) -> bool {
    if records.is_empty() {
        return true;
    }
    // Never sealed for nowhere: with no mailbox to reach, the ids wait (engine/block.rs my_mailboxes).
    if crate::engine::block::my_mailboxes(gs) == 0 {
        return false;
    }
    let at = now_ms();
    for text in calendar_mine::note_texts(records) {
        let Some((put, _note_id)) = crate::engine::block::note_put_text(gs, &text, at) else { return false };
        if crate::engine::block::to_my_mailboxes(gs, &put.to_string()) == 0 {
            return false;
        }
    }
    true
}

/// An opened, signature-checked DM: true when it is a calendar note, which is never stored, listed
/// or shown. One from me to me is merged into my events and saved; one from anyone else is dropped
/// unread.
pub(crate) fn screens_dm(gs: &mut GuiState, inner: &DmInner) -> bool {
    if !calendar_mine::is_note(&inner.text) {
        return false;
    }
    let me = gs.profile.profile_public_key.clone();
    if me.is_empty() || inner.from != me || inner.to != me {
        log::warn!("a calendar note not from us to us was dropped unread");
        return true;
    }
    calendar_mine::sync(gs);
    if !calendar_mine::ready(gs) {
        return true;
    }
    if gs.tools.calendar.apply(calendar_mine::parse_note(&inner.text)) {
        calendar_mine::save_if_changed(gs);
    }
    true
}

#[cfg(test)]
#[path = "calendar_notes_tests.rs"]
mod tests;
