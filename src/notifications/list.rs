//! The in-app list (rung 2, docs/design/notifications.md section 3): the last [`KEPT`] notices,
//! behind the bell in the header, with the count of the ones not yet seen.
//!
//! - **What goes in:** whatever THE rule lets through ([`super::Outcome::list`]), also with the
//!   window in front and with desktop notices and sound both off. A line already on screen and a
//!   line inside the burst guard are not listed.
//! - **A burst is one entry:** a later notice for a conversation whose entry has not been seen yet
//!   folds into that entry (its sender and time are the latest, and it moves to the top), so an
//!   hour of chatting while the panel stays shut is one entry, not one every five seconds.
//! - **Seen means the panel was opened** ([`List::mark_seen`]).
//! - **Kept in memory for the run only, never written to disk** (rung 4 adds the encrypted local
//!   store beside the DMs). What was said is kept only when the person's "What a notice shows"
//!   setting shows the message at the time it arrives; otherwise only who, where and when.
//! - The unseen counts, one for each of the two groups (data.rs `Group`: from people, from the game),
//!   are kept as they change, so the bell reads them in constant time each frame.

use std::collections::VecDeque;

use super::data::{self, GROUPS};
use super::decide::Candidate;
use super::settings::Show;

/// How many notices the list keeps; past this, the oldest go.
pub const KEPT: usize = 100;

/// One notice in the list.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The kind's id in the data file.
    pub kind: String,
    /// The server it came through, normalised (`chat::norm_server_url`).
    pub server: String,
    /// A server's room it was said in; `None` for a conversation with a person.
    pub room: Option<String>,
    /// What the Chat page shows it under: "dm:<key>", or the room's id.
    pub conversation: String,
    /// Who wrote it, as the app showed them.
    pub sender: String,
    /// The room's name.
    pub room_name: String,
    /// What was said, only when the person's setting showed the message when it arrived.
    pub text: Option<String>,
    /// Unix seconds of its latest notice.
    pub at: i64,
    /// The panel has been opened since it arrived.
    pub seen: bool,
    /// A Commons room (`Candidate::commons`): one room whichever carrier brought it.
    pub commons: bool,
    /// A game event's id, how many it stands for, and a kind's variant (rung 3, `Candidate`).
    pub event: String,
    pub count: u32,
    pub variant: String,
}

impl Entry {
    /// The entry for the notice `c` that arrived at `now`, keeping `text` (the message, only when
    /// the person's setting shows it).
    pub fn of(c: &Candidate, text: Option<String>, now: i64) -> Entry {
        Entry {
            kind: c.kind.clone(),
            server: c.server.clone(),
            room: c.room.clone(),
            conversation: c.conversation.clone(),
            sender: c.sender.clone(),
            room_name: c.room_name.clone(),
            text,
            at: now,
            seen: false,
            commons: c.commons,
            event: c.event.clone(),
            count: c.count,
            variant: c.variant.clone(),
        }
    }

    /// The candidate the notice's words are built from (`decide::words`); the text is empty when
    /// it was not kept.
    pub fn candidate(&self) -> Candidate {
        Candidate {
            kind: self.kind.clone(),
            server: self.server.clone(),
            room: self.room.clone(),
            conversation: self.conversation.clone(),
            sender: self.sender.clone(),
            room_name: self.room_name.clone(),
            text: self.text.clone().unwrap_or_default(),
            commons: self.commons,
            event: self.event.clone(),
            count: self.count,
            variant: self.variant.clone(),
            ..Default::default()
        }
    }
}

/// The list, newest first.
#[derive(Debug, Default)]
pub struct List {
    entries: VecDeque<Entry>,
    /// For each group, in the data file's order.
    unseen: [usize; GROUPS],
}

impl List {
    /// Add the notice `c` that arrived at `now`, as `show` allows its words to be kept.
    pub fn add(&mut self, c: &Candidate, show: Show, now: i64) {
        let text = (show == Show::NameAndText && !c.text.is_empty()).then(|| c.text.clone());
        // The same conversation: the burst guard's key (`decide::burst_key`), so a Commons room's copy
        // from a second carrier folds into the first's entry.
        let key = super::decide::burst_key(c);
        let same = |e: &Entry| !e.seen && e.kind == c.kind && super::decide::key_of(&e.server, &e.conversation, e.room.as_deref(), e.commons) == key;
        if let Some(i) = self.entries.iter().position(same) {
            if let Some(mut e) = self.entries.remove(i) {
                e.sender = c.sender.clone();
                e.room_name = c.room_name.clone();
                e.text = text;
                e.at = now;
                // A game event's later batch adds to the count; the newest variant names it.
                e.count = e.count.saturating_add(c.count);
                e.variant = c.variant.clone();
                self.entries.push_front(e);
            }
            return;
        }
        self.entries.push_front(Entry::of(c, text, now));
        self.unseen[data::get().group_of(&c.kind)] += 1;
        while self.entries.len() > KEPT {
            if let Some(old) = self.entries.pop_back().filter(|old| !old.seen) {
                self.unseen[data::get().group_of(&old.kind)] -= 1;
            }
        }
    }

    /// How many notices the person has not seen yet (the number on the chat button, where there is no bell).
    pub fn unseen(&self) -> usize {
        self.unseen.iter().sum()
    }

    /// The same for each group: the bell's two numbers.
    pub fn unseen_by_group(&self) -> [usize; GROUPS] {
        self.unseen
    }

    /// The panel was opened: every notice in it is seen.
    pub fn mark_seen(&mut self) {
        if self.unseen() == 0 {
            return;
        }
        for e in self.entries.iter_mut() {
            e.seen = true;
        }
        self.unseen = [0; GROUPS];
    }

    /// Every notice, newest first.
    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Empty the list (the panel's Clear).
    pub fn clear(&mut self) {
        self.entries.clear();
        self.unseen = [0; GROUPS];
    }
}
