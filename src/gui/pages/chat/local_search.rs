//! Finding words inside private conversations, on this device only (2026-12-08; gap C12 of
//! docs/design/mobile-pilot.md, "Searching inside direct messages and groups").
//!
//! WHAT IS SEARCHED. Only what this app already holds unlocked: the direct messages and the scratch
//! pad notes in the open message store (`net::dm_store::DmStore`, already decrypted in memory once
//! the key is unlocked and a conversation was opened), and the messages of the conversation open now
//! as its list holds them (a group's last few hundred, a room's loaded history). Nothing new is
//! decrypted for a search and nothing is fetched: a group not open now is not searched, because
//! its messages are unlocked only when it is opened (the dialog says so). A locked key, or a store
//! not opened yet, is said in words instead of found nothing.
//!
//! NOTHING LEAVES THE DEVICE. This file reads `GuiState` and writes only its own `LocalSearch`; it
//! never touches the connection, the network or the disk (`local_search_tests.rs` proves it two
//! ways: a run with a recording connection sends nothing, and a scan of this file and the dialog's
//! local part finds no network name). The one search that asks a server, a ROOM's history, is its
//! own button in `search_dialog.rs`, offered only in a room, and says the server sees the words.
//!
//! HOW WORDS ARE MATCHED: `humanity_core::text_find` (a normalised substring match aligned to
//! letters, every writing system, accents a choice), the same as the website's
//! `web/shared/text-find.js`, both held to one list of cases.
//!
//! OFF THE FRAME. A search reads a few thousand messages a frame at most: each frame it works for
//! [`SLICE`] and stops, asking for the next frame, so 50,000 messages never hang the app (measured
//! in `local_search_tests.rs`). The results keep the newest [`MAX_HITS`] and count the rest.
//!
//! REUSE (CLAUDE.md, the no-caches rule): what a finished search found is kept to draw on the next
//! frames, tagged with the words, the choices, the conversation and the store's version
//! (`DmStore::version`, bumped on every change), and found again when any of them moves; a search
//! over an open group's or room's list (no version there) is run again every [`RERUN_EVERY`]; and
//! with reuse turned off (the Dev page, `HUMANITY_NO_REUSE=1`) it is run again as soon as it
//! finishes ([`search_due`]). Nothing is kept on disk.

use std::borrow::Cow;
use std::time::{Duration, Instant};

use humanity_core::i18n::t;
use humanity_core::text_find::{self, Query, Snippet};

use crate::gui::GuiState;

/// The most results kept and drawn: the newest, the rest counted.
pub(crate) const MAX_HITS: usize = 200;
/// How long a search works in one frame before it gives the frame back.
pub(crate) const SLICE: Duration = Duration::from_millis(3);
/// How often a search over an open group's or room's list (which has no version) runs again.
pub(crate) const RERUN_EVERY: Duration = Duration::from_secs(2);
/// Messages read between looks at the clock.
const CHECK_EVERY: usize = 32;
/// A result's words: this many characters before the first found word, this many in all.
const SNIPPET_BEFORE: usize = 30;
const SNIPPET_WIDTH: usize = 120;
/// How long a chosen result waits for its row to be drawn, and how long the row then shows it.
pub(crate) const JUMP_WAIT: Duration = Duration::from_secs(15);
pub(crate) const JUMP_GLOW: Duration = Duration::from_secs(2);

/// Where the search looks.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Scope {
    /// The conversation open now.
    #[default]
    Here,
    /// Every direct message and the scratch pad on this device, and the group open now.
    Private,
    /// A room's history, asked of its server (`search_dialog.rs`): never searched here.
    Server,
}

/// Where a found message lives.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Place {
    /// A direct conversation with this key.
    Dm(String),
    /// The scratch pad.
    Scratch,
    /// The conversation open now (a group or a room), as its list holds it: its channel.
    Open(String),
}

impl Place {
    /// The chat channel that shows it.
    pub(crate) fn channel(&self) -> String {
        match self {
            Place::Dm(peer) => format!("dm:{peer}"),
            Place::Scratch => "scratchpad".to_string(),
            Place::Open(channel) => channel.clone(),
        }
    }
}

/// One message found.
#[derive(Clone, Debug)]
pub(crate) struct Hit {
    pub place: Place,
    pub sender_key: String,
    pub sender_name: String,
    pub ts_ms: u64,
    /// The words around what was found, on one line, with the found words marked.
    pub snippet: Snippet,
}

/// What a search was asked, to tell whether what it found still answers it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Tag {
    words: String,
    keep_accents: bool,
    scope: Scope,
    channel: String,
    /// The message store's version when it covers the store (`DmStore::version`).
    store: Option<u64>,
}

/// A line of the open conversation's list, read when the search starts.
struct Line {
    sender_key: String,
    sender_name: String,
    text: String,
    ts_ms: u64,
}

/// A search under way.
struct Job {
    tag: Tag,
    query: Query,
    places: Vec<Place>,
    place_at: usize,
    /// Messages of the current place already read, counted back from its newest.
    back: usize,
    open_lines: Vec<Line>,
    hits: Vec<Hit>,
    total: usize,
    /// Run again for the same question (the schedule, or reuse off): the last results stay shown
    /// until it finishes, so the list does not empty and fill again.
    again: bool,
}

/// What a finished search found.
struct Found {
    tag: Tag,
    hits: Vec<Hit>,
    total: usize,
    at: Instant,
}

/// A result chosen: its row is scrolled into view and outlined when the list draws it.
pub(crate) struct Jump {
    pub channel: String,
    pub ts_ms: u64,
    pub sender_key: String,
    asked: Instant,
    shown: Option<Instant>,
}

/// Why nothing can be searched, said in words.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Blocked {
    /// The key is locked: nothing private is unlocked to search.
    Locked,
    /// The key is unlocked but the message store was never opened this run.
    NotOpen,
}

/// The search dialog's own state (`GuiState.chat.chat_local_search`).
#[derive(Default)]
pub(crate) struct LocalSearch {
    pub scope: Scope,
    /// Accents must match exactly (off: "cafe" finds "café").
    pub keep_accents: bool,
    /// The dialog was open last frame (it chooses its scope and focuses the box when it opens).
    pub(crate) was_open: bool,
    job: Option<Job>,
    // reuse: site: what the last finished search found, drawn until the next one finishes: tagged with the words, the choices, the conversation and DmStore::version, searched again when any moves, every RERUN_EVERY over an open list, and at once when it finishes with the switch off (`search_due`)
    found: Option<Found>,
    pub jump: Option<Jump>,
}

/// Is it time to search again for `want`? (The keep-or-build decision, pure: `reuse` is
/// `reuse::enabled()` at the call site, a parameter so a test drives both arms.) Yes when nothing
/// was found for it yet, when the question or the store moved, when reuse is off, or when it covers
/// an open list (`over_list`, no version) and its last run is `RERUN_EVERY` old.
pub(crate) fn search_due(have: Option<(&Tag, Instant)>, want: &Tag, over_list: bool, now: Instant, reuse: bool) -> bool {
    let Some((have, at)) = have else { return true };
    if !humanity_core::reuse::keeps(Some(have), want, reuse) {
        return true;
    }
    over_list && now.duration_since(at) >= RERUN_EVERY
}

impl LocalSearch {
    /// Forget the search (the dialog closed).
    pub(crate) fn close(&mut self) {
        self.job = None;
        self.found = None;
        self.was_open = false;
    }

    /// The results to draw now: a new search's as they come in, else the last finished one's.
    pub(crate) fn hits(&self) -> &[Hit] {
        match &self.job {
            Some(job) if !job.again => &job.hits,
            _ => self.found.as_ref().map(|f| f.hits.as_slice()).unwrap_or(&[]),
        }
    }

    /// How many messages were found in all (more than `hits` when past `MAX_HITS`).
    pub(crate) fn total(&self) -> usize {
        match &self.job {
            Some(job) if !job.again => job.total,
            _ => self.found.as_ref().map(|f| f.total).unwrap_or(0),
        }
    }

    /// Is a new search still reading (its results so far are drawn)?
    pub(crate) fn searching(&self) -> bool {
        self.job.as_ref().is_some_and(|j| !j.again)
    }

    /// Choose a result: open its conversation (`open` does it) and wait for its row.
    pub(crate) fn jump_to(&mut self, hit: &Hit, now: Instant) {
        self.jump = Some(Jump { channel: hit.place.channel(), ts_ms: hit.ts_ms, sender_key: hit.sender_key.clone(), asked: now, shown: None });
    }

    /// Is a chosen result still waiting for its row (the list must not stick to its bottom)?
    pub(crate) fn jump_waiting(&self, now: Instant) -> bool {
        self.jump.as_ref().is_some_and(|j| j.shown.is_none() && now.duration_since(j.asked) < JUMP_WAIT)
    }
}

/// Why the private messages cannot be searched now, if they cannot.
pub(crate) fn blocked(state: &GuiState) -> Option<Blocked> {
    if state.chat.dm_store.is_some() {
        return None;
    }
    Some(if state.identity.identity_keys.is_none() { Blocked::Locked } else { Blocked::NotOpen })
}

/// Does `scope`, from the conversation open now, read the message store?
pub(crate) fn reads_store(scope: Scope, channel: &str) -> bool {
    match scope {
        Scope::Here => channel.starts_with("dm:") || channel == "scratchpad",
        Scope::Private => true,
        Scope::Server => false,
    }
}

/// Does `scope`, from the conversation open now, read the open conversation's list?
fn reads_list(scope: Scope, channel: &str) -> bool {
    match scope {
        Scope::Here => !channel.starts_with("dm:") && channel != "scratchpad",
        Scope::Private => channel.starts_with("p2pgroup:"),
        Scope::Server => false,
    }
}

/// One frame of the search: start, continue or run again what the dialog asks (`words`, the
/// scope and the accents choice in `state.chat_local_search`), working for at most `budget`.
/// Returns true while it is still reading (the caller asks for another frame).
pub(crate) fn tick(state: &mut GuiState, words: &str, budget: Duration, now: Instant) -> bool {
    let ls = &state.chat.chat_local_search;
    let scope = ls.scope;
    if scope == Scope::Server || words.trim().is_empty() {
        state.chat.chat_local_search.job = None;
        state.chat.chat_local_search.found = None;
        return false;
    }
    let channel = state.chat.chat_active_channel.clone();
    let store = if reads_store(scope, &channel) { state.chat.dm_store.as_ref().map(|s| s.version()) } else { None };
    let want = Tag { words: words.to_string(), keep_accents: ls.keep_accents, scope, channel, store };
    let over_list = reads_list(scope, &want.channel);

    // A search under way for this very question goes on; one for another question stops.
    let mut job = state.chat.chat_local_search.job.take().filter(|j| j.tag == want);
    if job.is_none() {
        let found = state.chat.chat_local_search.found.as_ref();
        if !search_due(found.map(|f| (&f.tag, f.at)), &want, over_list, now, humanity_core::reuse::enabled()) {
            return false;
        }
        // The same question asked again (the store moved, the schedule, reuse off): the last
        // results stay drawn until the new run finishes.
        let again = found.is_some_and(|f| Tag { store: want.store, ..f.tag.clone() } == want);
        job = start(state, want, again);
    }
    let Some(mut job) = job else {
        state.chat.chat_local_search.found = None;
        return false;
    };
    let done = run(&mut job, state, budget);
    let ls = &mut state.chat.chat_local_search;
    if done {
        ls.found = Some(Found { tag: job.tag, hits: job.hits, total: job.total, at: now });
        false
    } else {
        ls.job = Some(job);
        true
    }
}

/// A new search for `tag`: the places it reads, in order, and the open list's lines.
fn start(state: &GuiState, tag: Tag, again: bool) -> Option<Job> {
    let query = Query::new(&tag.words, !tag.keep_accents)?;
    let mut places = Vec::new();
    let channel = tag.channel.as_str();
    match tag.scope {
        Scope::Here => {
            if let Some(peer) = channel.strip_prefix("dm:") {
                places.push(Place::Dm(peer.to_string()));
            } else if channel == "scratchpad" {
                places.push(Place::Scratch);
            } else {
                places.push(Place::Open(channel.to_string()));
            }
        }
        Scope::Private => {
            // Newest conversation first, so the newest results come in first.
            if let Some(store) = state.chat.dm_store.as_ref() {
                places.extend(store.conversations().into_iter().map(|c| Place::Dm(c.peer)));
            }
            places.push(Place::Scratch);
            if channel.starts_with("p2pgroup:") {
                places.push(Place::Open(channel.to_string()));
            }
        }
        Scope::Server => return None,
    }
    let open_lines = if places.iter().any(|p| matches!(p, Place::Open(_))) { open_lines(state, channel) } else { Vec::new() };
    Some(Job { tag, query, places, place_at: 0, back: 0, open_lines, hits: Vec::new(), total: 0, again })
}

/// The open conversation's messages as its list draws them (a room's carriers merged, the app's own
/// lines left out), read once when a search starts: already-unlocked words, a few hundred at most.
fn open_lines(state: &GuiState, channel: &str) -> Vec<Line> {
    let room = super::commons_room_of(channel);
    let linked = room.map(|room| super::commons_carriers(state, room));
    let horizon = room.zip(linked.as_ref()).and_then(|(room, l)| super::commons::commons_horizon(state, room, l));
    super::rows::in_conversation(&state.chat.chat_messages, &state.chat.connections, linked.as_ref(), horizon, channel)
        .into_iter()
        .filter(|m| m.origin.voice().is_none())
        .map(|m| Line { sender_key: m.sender_key.clone(), sender_name: m.sender_name.clone(), text: m.content.clone(), ts_ms: m.timestamp_ms })
        .collect()
}

/// Read messages until `budget` is spent or every place is read; true when every place is.
fn run(job: &mut Job, state: &GuiState, budget: Duration) -> bool {
    // The open list's lines are lent out while they are read, so a found one can be kept.
    let lines = std::mem::take(&mut job.open_lines);
    let done = read(job, state, &lines, budget);
    job.open_lines = lines;
    done
}

/// `run`'s reading, with the open list's `lines` beside the job.
fn read(job: &mut Job, state: &GuiState, lines: &[Line], budget: Duration) -> bool {
    let began = Instant::now();
    let mut seen = 0usize;
    let me = state.profile.profile_public_key.as_str();
    while job.place_at < job.places.len() {
        let place = job.places[job.place_at].clone();
        let len = match &place {
            Place::Dm(peer) => state.chat.dm_store.as_ref().map(|s| s.conversation(peer).len()).unwrap_or(0),
            Place::Scratch => state.chat.dm_store.as_ref().map(|s| s.scratch_notes().len()).unwrap_or(0),
            Place::Open(_) => lines.len(),
        };
        while job.back < len {
            let i = len - 1 - job.back;
            job.back += 1;
            seen += 1;
            let (sender, name, text, ts) = match &place {
                Place::Dm(peer) => {
                    let Some(m) = state.chat.dm_store.as_ref().and_then(|s| s.conversation(peer).get(i)) else { continue };
                    (m.from.as_str(), None, m.text.as_str(), m.ts)
                }
                Place::Scratch => {
                    let Some(n) = state.chat.dm_store.as_ref().and_then(|s| s.scratch_notes().get(i)) else { continue };
                    (me, None, n.text.as_str(), n.ts)
                }
                Place::Open(_) => {
                    let l = &lines[i];
                    (l.sender_key.as_str(), Some(l.sender_name.as_str()), l.text.as_str(), l.ts_ms)
                }
            };
            look_at(job, state, &place, sender, name, text, ts);
            if seen % CHECK_EVERY == 0 && began.elapsed() >= budget {
                return false;
            }
        }
        job.place_at += 1;
        job.back = 0;
    }
    true
}

/// One message: counted and, when among the newest `MAX_HITS`, kept with its words around.
/// `name`: the name the open list gives its sender (a direct message's is found from the key).
fn look_at(job: &mut Job, state: &GuiState, place: &Place, sender: &str, name: Option<&str>, text: &str, ts: u64) {
    // A person we blocked: their words are not drawn, so they are not found either.
    if crate::engine::block::is_blocked(state, sender) {
        return;
    }
    let Some(words) = words_of(state, sender, text) else { return };
    let Some(marks) = job.query.find(&words) else { return };
    job.total += 1;
    // Newest first: past the limit, only a message newer than the oldest kept gets in.
    let at = job.hits.partition_point(|h| h.ts_ms >= ts);
    if at >= MAX_HITS {
        return;
    }
    let sender_name = match name {
        Some(n) => n.to_string(),
        _ if sender == state.profile.profile_public_key => {
            if state.profile.user_name.is_empty() { t("chat_find.you").to_string() } else { state.profile.user_name.clone() }
        }
        _ => crate::engine::dm::dm_display_name(state, sender),
    };
    let snippet = text_find::snippet(&words, &marks, SNIPPET_BEFORE, SNIPPET_WIDTH);
    job.hits.insert(at, Hit { place: place.clone(), sender_key: sender.to_string(), sender_name, ts_ms: ts, snippet });
    job.hits.truncate(MAX_HITS);
}

/// The words a message shows, as its row draws them, or None when it shows none to find: a file
/// is its name (never its address or its key), an invitation is its group's name, a control
/// message is never words, and what the protected setup withholds from a sender stays withheld.
pub(crate) fn words_of<'a>(state: &GuiState, sender: &str, text: &'a str) -> Option<Cow<'a, str>> {
    if text.starts_with(crate::net::dm_pq::FILE_MARKER) {
        let file = crate::net::dm_pq::parse_file_marker(text)?;
        return (!crate::engine::protected::hides_pictures_from(state, sender)).then_some(Cow::Owned(file.name));
    }
    if let Some(inv) = super::people::group_invite::parse(text) {
        return Some(Cow::Owned(super::people::group_invite::preview(&inv)));
    }
    if text.starts_with("[[hum:") {
        return None;
    }
    // A sender whose pictures and files are withheld (protected.rs `withheld`): none of their links
    // is searched (a little more than the row withholds, never less; the website does the same).
    if is_link_holder(text) && crate::engine::protected::hides_pictures_from(state, sender) {
        return Some(Cow::Owned(text.split_whitespace().filter(|w| !is_link_holder(w)).collect::<Vec<_>>().join(" ")));
    }
    Some(Cow::Borrowed(text))
}

/// Does `text` hold a link (an address or an uploaded file's path)?
fn is_link_holder(text: &str) -> bool {
    text.contains("://") || text.contains("/uploads/")
}

/// The conversation's name for a result's header.
pub(crate) fn place_name(state: &GuiState, place: &Place) -> String {
    match place {
        Place::Dm(peer) => crate::engine::dm::dm_display_name(state, peer),
        Place::Scratch => t("chat_find.scratch_pad").to_string(),
        Place::Open(channel) => match channel.strip_prefix("p2pgroup:") {
            Some(gid) => state.chat.p2p_groups.iter().find(|g| g.group_id == gid).map(|g| g.name.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| t("chat_find.group").to_string()),
            None => format!("#{channel}"),
        },
    }
}

/// Open a result's conversation at its message: the conversation shown (a direct one loaded from
/// the store, as its row in the list does), the dialog closed, and the row waited for.
pub(crate) fn open(state: &mut GuiState, hit: &Hit, now: Instant) {
    let channel = hit.place.channel();
    if state.chat.chat_active_channel != channel {
        match &hit.place {
            Place::Dm(peer) => super::open_dm_conversation(state, peer),
            Place::Scratch => {
                state.chat.chat_active_channel = channel;
                crate::engine::dm::load_scratchpad(state);
            }
            // The open list's own conversation: still the one open, or it was left.
            Place::Open(c) => state.chat.chat_active_channel = c.clone(),
        }
    }
    state.chat.chat_local_search.jump_to(hit, now);
    state.chat.chat_search_open = false;
}

/// The message list's hook, called once per row drawn (rows.rs): the chosen result's row, from
/// `top` to the cursor now, is scrolled to the middle of the list once and outlined for
/// `JUMP_GLOW`, then the choice is forgotten.
pub(crate) fn mark_row(ui: &mut egui::Ui, theme: &crate::gui::theme::Theme, ls: &mut LocalSearch, msg: &crate::gui::ChatMessage, top: f32) {
    let Some(jump) = ls.jump.as_mut() else { return };
    if jump.channel != msg.channel || jump.ts_ms != msg.timestamp_ms || jump.sender_key != msg.sender_key {
        return;
    }
    let rect = egui::Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=ui.cursor().top().max(top + 1.0));
    let now = Instant::now();
    let shown = *jump.shown.get_or_insert_with(|| {
        ui.scroll_to_rect(rect, Some(egui::Align::Center));
        now
    });
    if now.duration_since(shown) < JUMP_GLOW {
        ui.painter().rect_stroke(rect, theme.border_radius, egui::Stroke::new(2.0, theme.accent()), egui::StrokeKind::Inside);
        ui.ctx().request_repaint();
    } else {
        ls.jump = None;
    }
}

/// The parts of `marks` inside a snippet, as byte ranges (for the tests' reading).
#[cfg(test)]
pub(crate) fn marked<'a>(s: &'a Snippet) -> Vec<&'a str> {
    s.marks.iter().map(|r| &s.text[r.clone()]).collect()
}

#[cfg(test)]
#[path = "local_search_tests.rs"]
mod tests;
