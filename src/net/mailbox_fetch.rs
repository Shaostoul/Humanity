//! One connection's own mailbox fetch (section 10o O1 of docs/design/blocking-and-safe-mode.md,
//! 2026-10-10), without a socket.
//!
//! WHY. Every device signed in as a person receives every `dm_batch` page, because they share one
//! mailbox and the relay sends a page to every socket of that key. Before 10o the app counted any
//! last page as "my mailbox was read" (10n N7) and moved its read position (the DM store's
//! high-water mark) on any page and on any live `dm_new`. So another device's fetch could start
//! this one's pass sweep before this device had read its own mail, and with a backlog over one
//! page, a live DM moved the position past rows never read, choice notes included: the next page
//! was asked for from there, and those rows were never fetched.
//!
//! The rule now: every `dm_fetch` carries a fresh random `ref`, which the relay echoes on that
//! fetch's page (`src/relay/handlers/msg_handlers.rs` `handle_dm_fetch`). A page carrying any other
//! ref, or none, is another device's (or a stale one) and is ignored entirely: its rows come in this
//! device's own fetch anyway. The mailbox counts as read only on the last page (`done`) carrying
//! this connection's own ref; the next page is asked for from the last id of this connection's own
//! previous page; and until its own fetch is done, a live `dm_new` is handled but does not move the
//! read position (engine/mailbox.rs).
//!
//! A LIVE ROW MOVES THE READ POSITION ONLY WHEN IT IS THE VERY NEXT NUMBER (2026-12-08,
//! docs/BUGS.md BUG-466). The relay sends every live `dm_new` through one broadcast channel shared
//! by everything it sends, and a socket that falls behind that channel skips to the present
//! instead of being disconnected (`src/relay/relay.rs` `recv_skipping_lag`): the envelopes it
//! skipped never reach it. Until this date a live row moved the read position to its own number
//! whatever came before it, so when row N was skipped and row N+1 arrived, the position jumped to
//! N+1 and N was never fetched, not even by the next connection. A mailbox's numbers run one by
//! one (`src/relay/storage/dms.rs` `next_number`), so [`MailboxFetch::live`] moves the position
//! only to the number right after it; a number past that means rows between never reached this
//! connection, and it fetches again from the read position ([`MailboxFetch::again`]), whose pages
//! bring every missing row and move the position past them. The first envelope of a day starts at
//! that day's base, a jump too, and costs one such fetch.
//!
//! Held per connection: on GuiState for the server we are on (`dm_fetch`), on each parked
//! connection (`ServerConnection.mailbox`), carried through park and unpark.

use serde_json::{json, Value};

/// What a live `dm_new` does to this connection's read position (BUG-466, [`MailboxFetch::live`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Live {
    /// The very next number after the read position: move the read position to it.
    Move,
    /// Leave the read position as it is: a fetch of this connection's is still waiting for its
    /// pages, which bring the row, or the row is at or below the read position already (a
    /// duplicate, or a row a page brought before its live copy came).
    Hold,
    /// A number past the next one: rows between never reached this connection. Fetch from the read
    /// position ([`MailboxFetch::again`]); its pages move the position past every row they bring.
    Fetch,
}

/// This connection's own mailbox fetch. A new socket starts from `Default` (nothing sent, nothing
/// read).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MailboxFetch {
    /// The fetch went out on this connection (its first `dm_fetch`): once per connection.
    pub sent: bool,
    /// Its last page, carrying its own ref, has been read and applied (10n N7: only then does the
    /// pass sweep run, and only then does a live `dm_new` move the read position).
    pub done: bool,
    /// The ref of the `dm_fetch` this connection waits on. A page carrying any other is not ours.
    reference: Option<String>,
    /// Where the next page starts: the last id of this connection's own previous page (the read
    /// position the fetch began from, before its first page).
    after: i64,
}

/// What a `dm_batch` page is to this connection.
#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    /// Not ours: another device's page, a stale one, or one with no ref. Nothing is done with it,
    /// not its rows, not the read position, not "the mailbox was read".
    Foreign,
    /// One of this connection's own pages: apply its rows, then move the read position to
    /// `last_id`.
    Own {
        /// The largest row id on it (0 on an empty page).
        last_id: i64,
        /// The next `dm_fetch` to send (`done: false`): a fresh ref, paging from `last_id`.
        next: Option<Value>,
        /// It was the last page: this connection's mailbox is read.
        read: bool,
    },
}

impl MailboxFetch {
    /// A connection whose mailbox has been read, for tests that start after that.
    #[cfg(test)]
    pub fn already_read() -> Self {
        Self { sent: true, done: true, ..Default::default() }
    }

    /// Begin this connection's fetch from `after_id` (the store's read position): the `dm_fetch`
    /// frame to send, carrying a fresh ref. None, changing nothing, when no ref can be made (no
    /// randomness from the system); the caller tries again on the next channel list.
    pub fn begin(&mut self, after_id: i64) -> Option<Value> {
        let reference = super::put_answers::new_ref()?;
        *self = Self { sent: true, done: false, reference: Some(reference.clone()), after: after_id };
        Some(json!({ "type": "dm_fetch", "after_id": after_id, "ref": reference }))
    }

    /// Has this connection's mailbox been read to its own last page? Until then the pass sweep
    /// waits (10n N7), and a live `dm_new` does not move the read position (10o O1): the row is
    /// still ahead of where this connection's own next page starts, so moving past it would skip
    /// every row between.
    pub fn is_read(&self) -> bool {
        self.sent && self.done
    }

    /// What a live `dm_new` numbered `id` does to the read position `high_water` (BUG-466). Hold
    /// while any fetch of this connection's waits for its pages (its first, 10o O1, or one begun by
    /// [`Self::again`]: they bring the row, and only one goes at a time); then Move when `id` is
    /// the very next number, Fetch when it is past that (rows between never reached this
    /// connection), and Hold when it is not past the read position (a duplicate).
    pub fn live(&self, id: i64, high_water: i64) -> Live {
        if !self.is_read() || self.reference.is_some() {
            return Live::Hold;
        }
        if id == high_water + 1 {
            Live::Move
        } else if id > high_water + 1 {
            Live::Fetch
        } else {
            Live::Hold
        }
    }

    /// Fetch again from `after_id` (the store's read position) because a live row skipped numbers
    /// (BUG-466, [`Live::Fetch`]) or the relay said this socket skipped frames (`resync`): the
    /// `dm_fetch` frame to send, with a fresh ref. A read mailbox stays counted as read, so nothing
    /// that waits for it pauses (10n N7 is about a connection that has not read its mailbox at
    /// all); a live row Holds until this fetch's last page, and its pages move the read position as
    /// a first fetch's do. A fetch still waiting (its page perhaps the frame skipped) is replaced:
    /// its page is not ours any more, and a first fetch's mailbox stays unread until this one's
    /// last page. None, changing nothing, before this connection began its fetch (that one comes on
    /// its own, from the same place), or when no ref can be made.
    pub fn again(&mut self, after_id: i64) -> Option<Value> {
        if !self.sent {
            return None;
        }
        let reference = super::put_answers::new_ref()?;
        self.reference = Some(reference.clone());
        self.after = after_id;
        Some(json!({ "type": "dm_fetch", "after_id": after_id, "ref": reference }))
    }

    /// The last page (`Page::Own { read: true }`) has been read and its rows applied: done, and no
    /// page is awaited any more.
    pub fn finish(&mut self) {
        self.done = true;
        self.reference = None;
    }

    /// Read a `dm_batch` frame: ours, or not. Ours only when it carries the ref of the fetch this
    /// connection waits on; each of our fetches gets one page back, so a ref is used once.
    pub fn page(&mut self, frame: &Value) -> Page {
        let ours = self.reference.is_some() && frame.get("ref").and_then(Value::as_str) == self.reference.as_deref();
        if !ours {
            return Page::Foreign;
        }
        let last_id = frame
            .get("messages")
            .and_then(Value::as_array)
            .map(|rows| rows.iter().filter_map(|m| m.get("id").and_then(Value::as_i64)).max().unwrap_or(0))
            .unwrap_or(0);
        let done = frame.get("done").and_then(Value::as_bool).unwrap_or(true);
        let from = self.after;
        self.after = from.max(last_id);
        // Each of our fetches gets one page back, so its ref is used once.
        self.reference = None;
        if done {
            // Not `done` yet: that is set by `finish` once the page's rows have been applied, so
            // nothing that waits for the mailbox runs halfway through its last page.
            return Page::Own { last_id, next: None, read: true };
        }
        // More rows remain, so this page was full and its last id is past where it started. A
        // page that did not move on would be asked for again forever: stop instead, unread (the
        // sweep then waits for the next connection, as when a server never sends its last page).
        if last_id <= from {
            log::warn!("a mailbox page said more remain but moved no further; fetch stopped");
            return Page::Own { last_id, next: None, read: false };
        }
        let next = super::put_answers::new_ref().map(|reference| {
            self.reference = Some(reference.clone());
            json!({ "type": "dm_fetch", "after_id": self.after, "ref": reference })
        });
        Page::Own { last_id, next, read: false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn batch(reference: Option<&str>, ids: &[i64], done: bool) -> Value {
        let mut frame = json!({ "type": "dm_batch", "messages": ids.iter().map(|i| json!({ "id": i, "content": "x" })).collect::<Vec<_>>(), "done": done });
        if let Some(r) = reference {
            frame["ref"] = json!(r);
        }
        frame
    }

    /// 10o O1 WITHOUT A SOCKET: a fetch carries a fresh ref; a page carrying another ref, or none,
    /// is not ours and changes nothing; our page that is not the last asks for the next one from
    /// its own last id, with a fresh ref (the old one is then not ours any more); our last page
    /// counts the mailbox read once its rows were applied (`finish`). A page that says more remain
    /// but moved no further stops the fetch unread instead of asking for the same page forever.
    /// Seen red 2026-10-10 with `page` taking every page as ours (the ref check removed): "a page
    /// with another device's ref is not ours" failed (left `Own { .. }`).
    #[test]
    fn only_pages_carrying_this_connections_ref_are_its_own() {
        let mut f = MailboxFetch::default();
        assert!(!f.is_read());
        assert_eq!(f.page(&batch(Some("abc"), &[1], true)), Page::Foreign, "nothing awaited, nothing ours");
        let first = f.begin(40).expect("a fetch");
        let mine = first["ref"].as_str().unwrap().to_string();
        assert_eq!((first["type"].as_str(), first["after_id"].as_i64()), (Some("dm_fetch"), Some(40)));
        assert_eq!(mine.len(), 32, "a fresh random ref");

        assert_eq!(f.page(&batch(Some("another-device"), &[41, 90], true)), Page::Foreign, "a page with another device's ref is not ours");
        assert_eq!(f.page(&batch(None, &[41, 90], true)), Page::Foreign, "nor one with none");
        assert!(!f.is_read(), "and neither counts the mailbox read");

        let Page::Own { last_id, next: Some(next), read: false } = f.page(&batch(Some(&mine), &[41, 57], false)) else { panic!("our first page") };
        assert_eq!(last_id, 57);
        assert_eq!(next["after_id"].as_i64(), Some(57), "the next page from the last id of our own page");
        let again = next["ref"].as_str().unwrap().to_string();
        assert_ne!(again, mine, "with a fresh ref");
        assert_eq!(f.page(&batch(Some(&mine), &[58], true)), Page::Foreign, "the old ref is used once");

        assert_eq!(f.page(&batch(Some(&again), &[58, 70], true)), Page::Own { last_id: 70, next: None, read: true });
        assert!(!f.is_read(), "not before its rows were applied");
        f.finish();
        assert!(f.is_read(), "our last page counts the mailbox read");
        assert_eq!(f.page(&batch(Some(&again), &[71], true)), Page::Foreign, "and nothing is awaited after it");

        // A new socket starts from Default: a page of the old socket's fetch, read after it
        // opened, neither pages on nor counts as the last page.
        let mut old = MailboxFetch::default();
        let r = old.begin(0).unwrap()["ref"].as_str().unwrap().to_string();
        old = MailboxFetch::default();
        assert_eq!(old.page(&batch(Some(&r), &[1], true)), Page::Foreign, "the old socket's page is not the new one's");

        let mut stuck = MailboxFetch::default();
        let r = stuck.begin(10).unwrap()["ref"].as_str().unwrap().to_string();
        assert_eq!(stuck.page(&batch(Some(&r), &[], false)), Page::Own { last_id: 0, next: None, read: false }, "no progress: stopped, unread");
        assert!(!stuck.is_read());
    }

    /// BUG-466 WITHOUT A SOCKET: a live row moves the read position only when it is the very next
    /// number. One past it (row N skipped by a socket that fell behind the relay's broadcast
    /// channel, N+1 arriving) fetches again from the read position instead, keeping the mailbox
    /// read; while that fetch waits, every live row Holds (one fetch at a time), and its own last
    /// page ends the wait. A row at or below the read position (a duplicate) Holds. The first
    /// envelope of a new day starts at that day's base (`day << DAY_SHIFT`): a jump, so one fetch.
    /// Seen red 2026-12-08 with `live` keeping the old rule (any number past the read position
    /// moves it): "N skipped, N+1 live: fetch again, never move past N" failed (left Move).
    #[test]
    fn a_live_row_moves_the_read_position_only_when_it_is_the_next_number() {
        const DAY_SHIFT: u32 = 20; // src/relay/storage/dms.rs DAY_SHIFT
        let day: i64 = 20_430;
        let hw = (day << DAY_SHIFT) + 6;
        let mut f = MailboxFetch::already_read();
        assert_eq!(f.live(hw + 1, hw), Live::Move, "the very next number moves the read position");
        assert_eq!(f.live(hw + 2, hw), Live::Fetch, "N skipped, N+1 live: fetch again, never move past N");
        assert_eq!(f.live(hw, hw), Live::Hold, "a duplicate leaves it");
        assert_eq!(f.live(hw - 3, hw), Live::Hold, "and so does an older row");
        assert_eq!(f.live((day + 1) << DAY_SHIFT, hw), Live::Fetch, "the first envelope of a new day jumps to the day's base: one fetch");

        let again = f.again(hw).expect("a fetch");
        assert_eq!((again["type"].as_str(), again["after_id"].as_i64()), (Some("dm_fetch"), Some(hw)), "from the read position");
        let r = again["ref"].as_str().unwrap().to_string();
        assert!(f.is_read(), "the mailbox stays counted as read while it waits");
        assert_eq!(f.live(hw + 3, hw), Live::Hold, "a later row while it waits starts no second fetch");
        assert_eq!(f.live(hw + 1, hw), Live::Hold, "nor moves the read position: the fetch brings it");
        assert_eq!(f.page(&batch(Some(&r), &[hw + 1, hw + 2, hw + 3], true)), Page::Own { last_id: hw + 3, next: None, read: true }, "its own page brings every row");
        f.finish();
        assert_eq!(f.live(hw + 4, hw + 3), Live::Move, "and after its last page the next number moves it again");

        // Before this connection's first fetch is done, nothing moves and nothing is fetched (10o O1).
        let mut first = MailboxFetch::default();
        first.begin(hw).unwrap();
        assert_eq!((first.live(hw + 1, hw), first.live(hw + 9, hw)), (Live::Hold, Live::Hold), "a first fetch running holds every live row");
    }

    /// BUG-466'S `resync` WITHOUT A SOCKET: the relay told this socket it skipped frames, so
    /// [`MailboxFetch::again`] fetches from the read position. Not before this connection began
    /// its fetch (that one comes on its own, from the same place). During a first fetch whose page
    /// may have been skipped, the new fetch takes over: the old ref's page is not ours any more,
    /// and the mailbox stays unread until the new fetch's own last page. After that, it is read.
    /// Seen red 2026-12-08 with `again` not asking whether the fetch began: "nothing before this
    /// connection's first fetch" failed (a fetch went).
    #[test]
    fn a_resync_fetches_from_the_read_position_and_never_before_the_first_fetch() {
        let mut fresh = MailboxFetch::default();
        assert_eq!(fresh.again(40), None, "nothing before this connection's first fetch");
        assert_eq!(fresh, MailboxFetch::default(), "and nothing changed");

        let mut f = MailboxFetch::default();
        let first = f.begin(40).unwrap()["ref"].as_str().unwrap().to_string();
        let Page::Own { next: Some(next), .. } = f.page(&batch(Some(&first), &[41, 42], false)) else { panic!("set up: its first page asks for the next") };
        let waiting = next["ref"].as_str().unwrap().to_string();
        let again = f.again(42).expect("a fetch");
        assert_eq!(again["after_id"].as_i64(), Some(42), "from the read position");
        let r = again["ref"].as_str().unwrap().to_string();
        assert_ne!(r, waiting);
        assert_eq!(f.page(&batch(Some(&waiting), &[43], true)), Page::Foreign, "the page that was waiting is not ours any more");
        assert!(!f.is_read(), "a first fetch's mailbox stays unread");
        assert_eq!(f.page(&batch(Some(&r), &[43], true)), Page::Own { last_id: 43, next: None, read: true }, "the new fetch's page is");
        f.finish();
        assert!(f.is_read(), "and its last page reads the mailbox");
    }
}
