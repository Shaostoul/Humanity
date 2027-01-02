//! Filling in a shared room's history from a linked server (2026-12-20, BUG-580). A line said in a
//! shared room goes to the linked servers as it is said (federation.rs `forward_to_federation`,
//! numbered in federation_log.rs), so a linked server holds what was said while it was linked, and
//! nothing from before. The operator, on public.guide's empty #announcements beside
//! united-humanity.us's 2,503 release posts: "Can we have the public guide announcements contain
//! the full list of the HumanityOS updates as well like united-humanity?"
//!
//! HOW. When a link comes up, this server asks it, one room at a time, for each room federated
//! here, which of ITS OWN posts the room holds: an index of (time, the author key's first 16
//! characters), newest first, [`INDEX_PAGE`] to a page (`fed_history_index`, answered by
//! `fed_history_index_page`). It works out the ones it does not hold, and asks for them
//! [`POSTS_PAGE`] at a time (`fed_history_get`, answered by `fed_history_posts` with as many as fit in
//! [`ANSWER_BUDGET`], naming the rest). Each post comes
//! signed with the linked server's key over the words a live line is signed over (federation.rs
//! `chat_words`), and is taken through the same checks as a live one (msg_handlers.rs
//! `take_federated_line`): stored, never shown live or notified, since it is history.
//!
//! WHY AN INDEX FIRST. A sweep that sent every post would send each one's signature (Dilithium3,
//! about 6.6 KB written out) for every post of every room on every link-up, and links come up at
//! every restart: some 38 MB a link-up for united-humanity.us's two rooms today. The index costs
//! about 40 bytes a post, and only what is missing is signed and sent. Nothing is kept across runs
//! (the no-caches rule), and it fills every hole: posts from before the link, a bot's posts from
//! before bots' posts travelled (api.rs `send_message`), and what a `fed_gap` (federation_log.rs)
//! skipped.
//!
//! WHAT IS NOT COPIED.
//! - On the answering side: only its own posts (not its copies of other servers' posts: each is
//!   its origin's to vouch for), only in a room federated there and open to Anyone (`travels`, the
//!   rule a live line goes by), and only from when the room opened to Anyone (what a visitor may
//!   read there, chat_access.rs).
//! - On the asking side: a copy removed here once (by a moderator here, by the expiry of old
//!   messages, or by its origin's delete) is never copied again (`fed_removed`, storage/
//!   federation_log.rs), so a removal here stays a removal; and a post older than this server keeps
//!   that room's messages for is not copied at all.
//!
//! PACING. One request is outstanding per link at a time; the next goes [`BETWEEN_PAGES`] after its
//! answer is taken. A request costs the answering side a database read and up to [`POSTS_PAGE`]
//! signatures, so it counts against that server's allowance as a catch-up request does
//! (federation_flow.rs `Kind::Resume`, 2 a second); one every half second keeps within it. A link
//! that goes down drops what was under way, and the next link-up starts again: what was copied is
//! held, so only what is still missing is asked for.

use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::sync::mpsc::UnboundedSender;

use crate::relay::handlers::federation::{chat_words, key_in_log, sign_with_server_key};
use crate::relay::relay::RelayState;

/// How many of a room's posts one index page names (about 40 bytes each).
pub const INDEX_PAGE: usize = 500;
/// How many posts one request asks for (each answered with its signature, about 6.6 KB written out).
pub const POSTS_PAGE: usize = 25;
/// The most one answer of posts may hold, written out. A linked server that dialed in is read on
/// the socket every app signs in on, which takes at most 128 KB a message (relay/mod.rs); a post
/// with its signature, its author's key and up to 10,000 characters of words can reach about 21 KB,
/// so an answer stops short of this and names the posts it left out (`rest`), asked for next.
/// (Found 2026-12-20: 25 posts of a few words each were about 170 KB, and the link dropped.)
pub const ANSWER_BUDGET: usize = 96 * 1024;
/// How long after an answer is taken the next request goes.
pub const BETWEEN_PAGES: Duration = Duration::from_millis(500);
/// How many characters of an author's key name it in an index (a Dilithium3 key written out is
/// 3,904; a bot's is `bot_` and its name).
pub const KEY_SHOWN: usize = 16;

/// One post as an index names it: its time, and the first [`KEY_SHOWN`] characters of its author's key.
pub type Stamp = (u64, String);

/// Where one link's filling in stands: the rooms still to do, and in the room under way the posts
/// still to ask for and where the next index page starts.
#[derive(Debug, Default)]
pub struct Filling {
    rooms: VecDeque<String>,
    room: Option<String>,
    wanted: VecDeque<Stamp>,
    /// Ask for the next index page from here (inclusive), when the last one said there was more.
    next_index: Option<u64>,
    /// Posts copied in the room under way, for the log line when it is done.
    copied: usize,
}

/// The first [`KEY_SHOWN`] characters of `key`.
pub fn shown(key: &str) -> String {
    key.chars().take(KEY_SHOWN).collect()
}

fn send(tx: &UnboundedSender<String>, v: Value) {
    let _ = tx.send(v.to_string());
}

/// A link came up: start filling in every room federated here from it.
pub fn start(state: &Arc<RelayState>, peer: &str, tx: &UnboundedSender<String>) {
    let rooms: VecDeque<String> = state.db.get_federated_channels().unwrap_or_default().into();
    if rooms.is_empty() {
        return super::federation_still::start(state, peer, tx);
    }
    if let Ok(mut f) = state.fed.filling.lock() {
        f.insert(peer.to_string(), Filling { rooms, ..Default::default() });
    }
    next(state, peer, tx);
}

/// The log skipped numbers that this server missed (`fed_gap`) on a link that stayed up: what they said is found out by
/// filling in and asking anew. Not while that is under way, as it is when a link has just come up.
pub fn after_a_gap(state: &Arc<RelayState>, peer: &str, tx: &UnboundedSender<String>) {
    let filling = state.fed.filling.lock().is_ok_and(|f| f.contains_key(peer));
    if !filling && !super::federation_still::under_way(state, peer) {
        start(state, peer, tx);
    }
}

/// A link went down: what was under way is dropped (the next link-up starts again).
pub fn stop(state: &RelayState, peer: &str) {
    super::federation_still::stop(state, peer);
    if let Ok(mut f) = state.fed.filling.lock() {
        f.remove(peer);
    }
}

/// Send `peer` the next request of its filling in: the next posts wanted in the room under way, else
/// its next index page, else the next room's first; or end it when every room is done, and ask which of the copies held
/// here the peer no longer has (federation_still.rs).
fn next(state: &RelayState, peer: &str, tx: &UnboundedSender<String>) {
    let Ok(mut all) = state.fed.filling.lock() else { return };
    let Some(f) = all.get_mut(peer) else { return };
    if let Some(room) = f.room.clone() {
        if !f.wanted.is_empty() {
            let n = f.wanted.len().min(POSTS_PAGE);
            let stamps: Vec<Value> = f.wanted.drain(..n).map(|(ts, key)| json!([ts, key])).collect();
            return send(tx, json!({ "type": "fed_history_get", "channel": room, "stamps": stamps }));
        }
        if let Some(before) = f.next_index.take() {
            return send(tx, json!({ "type": "fed_history_index", "channel": room, "before": before }));
        }
        if f.copied > 0 {
            tracing::info!("Federation: copied {} of {}'s earlier posts in #{room}", f.copied, key_in_log(peer));
        }
        f.room = None;
        f.copied = 0;
    }
    match f.rooms.pop_front() {
        Some(room) => {
            f.room = Some(room.clone());
            send(tx, json!({ "type": "fed_history_index", "channel": room, "before": Value::Null }));
        }
        None => {
            all.remove(peer);
            drop(all);
            super::federation_still::start(state, peer, tx);
        }
    }
}

/// [`next`] after [`BETWEEN_PAGES`], on a task of its own: the link's read pump goes on
/// reading its live frames meanwhile.
fn next_later(state: &Arc<RelayState>, peer: &str, tx: &UnboundedSender<String>) {
    let (state, peer, tx) = (state.clone(), peer.to_string(), tx.clone());
    tokio::spawn(async move {
        tokio::time::sleep(BETWEEN_PAGES).await;
        next(&state, &peer, &tx);
    });
}

/// The oldest time this server keeps the messages of `channel` from (storage/keep_time.rs), or 0 when
/// it keeps them all.
pub(super) fn kept_from(state: &RelayState, channel: &str) -> u64 {
    match state.db.room_kept(channel) {
        minutes if minutes > 0 => crate::relay::storage::now_millis().saturating_sub(minutes as u64 * 60_000),
        _ => 0,
    }
}

// ── Answering ────────────────────────────────────────────────────────────────────────────────

/// From when `channel`'s posts may go to a linked server: when it is federated here and open to
/// Anyone, the time it opened (chat_access.rs); otherwise None, and nothing of it goes.
pub(super) fn shared_since(state: &RelayState, channel: &str) -> Option<i64> {
    if !state.db.is_channel_federated(channel).unwrap_or(false) || !crate::relay::chat_access::travels(&state.db, channel) {
        return None;
    }
    Some(crate::relay::chat_access::levels(&state.db, channel).2)
}

/// `fed_history_index`: which of this server's own posts `channel` holds at or before `before`
/// (all when None), newest first, [`INDEX_PAGE`] of them, and whether there are older ones.
pub fn serve_index(state: &RelayState, tx: &UnboundedSender<String>, channel: &str, before: Option<u64>) {
    let (stamps, more) = match shared_since(state, channel) {
        Some(since) => state.db.own_posts_index(channel, since, before, INDEX_PAGE, KEY_SHOWN).unwrap_or_default(),
        None => (Vec::new(), false),
    };
    let entries: Vec<Value> = stamps.iter().map(|(ts, key)| json!([ts, key])).collect();
    send(tx, json!({ "type": "fed_history_index_page", "channel": channel, "entries": entries, "more": more }));
}

/// `fed_history_get`: the posts named, each signed as a live line is, as many as fit in
/// [`ANSWER_BUDGET`] (at least one); the stamps left out are named in `rest`.
pub fn serve_posts(state: &RelayState, tx: &UnboundedSender<String>, channel: &str, stamps: &[Stamp]) {
    let stamps = &stamps[..stamps.len().min(POSTS_PAGE)];
    let mut posts: Vec<Value> = Vec::new();
    let mut rest: Vec<Value> = Vec::new();
    let mut size = 0;
    if let Some(since) = shared_since(state, channel) {
        for (i, stamp) in stamps.iter().enumerate() {
            let mut these = Vec::new();
            for (from_key, from_name, content, ts) in state.db.own_posts_at(channel, since, std::slice::from_ref(stamp)).unwrap_or_default() {
                let Some(sig) = sign_with_server_key(&state.db, &chat_words(&from_key, &from_name, channel, &content, ts)) else { continue };
                these.push(json!({ "from_key": from_key, "from_name": from_name, "content": content, "timestamp": ts, "signature": sig }));
            }
            let more: usize = these.iter().map(|p| p.to_string().len() + 1).sum();
            if !posts.is_empty() && size + more > ANSWER_BUDGET {
                rest = stamps[i..].iter().map(|(ts, key)| json!([ts, key])).collect();
                break;
            }
            size += more;
            posts.extend(these);
        }
    }
    send(tx, json!({ "type": "fed_history_posts", "channel": channel, "posts": posts, "rest": rest }));
}

// ── Taking ───────────────────────────────────────────────────────────────────────────────────

/// Whether an answer about `channel` from `peer` is one this server's filling in waits for: the
/// room under way. Anything else (a room already done, a link that went down and up) is dropped.
fn under_way(state: &RelayState, peer: &str, channel: &str) -> bool {
    state.fed.filling.lock().ok().is_some_and(|f| f.get(peer).is_some_and(|f| f.room.as_deref() == Some(channel)))
}

/// `fed_history_index_page`: note the posts not held here (nor removed here, nor older than this
/// server keeps), then ask for them.
pub fn take_index(state: &Arc<RelayState>, peer: &str, tx: &UnboundedSender<String>, v: &Value) {
    let channel = v["channel"].as_str().unwrap_or("");
    if !under_way(state, peer, channel) {
        return;
    }
    let entries: Vec<Stamp> = v["entries"]
        .as_array()
        .map(|a| a.iter().filter_map(|e| Some((e[0].as_u64()?, shown(e[1].as_str()?)))).collect())
        .unwrap_or_default();
    let from = kept_from(state, channel);
    let oldest = entries.iter().map(|e| e.0).min();
    let newest = entries.iter().map(|e| e.0).max();
    let have: HashSet<Stamp> = match (oldest, newest) {
        (Some(lo), Some(hi)) => state.db.fed_stamps_known(peer, channel, lo, hi, KEY_SHOWN).unwrap_or_default(),
        _ => HashSet::new(),
    };
    // A copy kept from before copies named their author is named by its time alone (an empty key).
    let wanted: Vec<Stamp> = entries.iter().filter(|e| e.0 >= from && !have.contains(*e) && !have.contains(&(e.0, String::new()))).cloned().collect();
    // The next index page starts at this page's oldest post (inclusive: two posts in one
    // millisecond on either side of the page are both named; one already held is not asked for),
    // unless that is no further back than this page began (a page of one millisecond: stop), or
    // what lies before is older than this server keeps.
    let more = v["more"].as_bool().unwrap_or(false);
    let next_index = match oldest {
        Some(lo) if more && lo >= from && newest != Some(lo) => Some(lo),
        _ => None,
    };
    if let Ok(mut all) = state.fed.filling.lock() {
        let Some(f) = all.get_mut(peer) else { return };
        f.wanted.extend(wanted);
        f.next_index = next_index;
    }
    next_later(state, peer, tx);
}

/// `fed_history_posts`: take each post as a live line is taken, stored and not shown live.
pub fn take_posts(state: &Arc<RelayState>, peer: &str, tx: &UnboundedSender<String>, v: &Value) {
    let channel = v["channel"].as_str().unwrap_or("").to_string();
    if !under_way(state, peer, &channel) {
        return;
    }
    let server_name = state.db.federated_server_name(peer);
    let from = kept_from(state, &channel);
    let mut copied = 0;
    for p in v["posts"].as_array().cloned().unwrap_or_default() {
        let timestamp = p["timestamp"].as_u64().unwrap_or(0);
        if timestamp < from {
            continue;
        }
        let s = |k: &str| p[k].as_str().unwrap_or("").to_string();
        let line = crate::relay::handlers::federation::FederatedLine {
            server_id: peer.to_string(),
            server_name: server_name.clone(),
            from_name: s("from_name"),
            content: s("content"),
            timestamp,
            channel: channel.clone(),
            signature: p["signature"].as_str().map(str::to_string),
            from_key: s("from_key"),
        };
        if crate::relay::handlers::federation::take_federated_line(state, &line) {
            copied += 1;
        }
    }
    // What did not fit in the answer is asked for next. A rest beside no posts at all would only
    // ask the same again, so it is dropped instead.
    let rest: Vec<Stamp> = v["rest"]
        .as_array()
        .map(|a| a.iter().filter_map(|e| Some((e[0].as_u64()?, shown(e[1].as_str()?)))).collect())
        .unwrap_or_default();
    let answered = v["posts"].as_array().is_some_and(|p| !p.is_empty());
    if let Ok(mut all) = state.fed.filling.lock() {
        if let Some(f) = all.get_mut(peer) {
            f.copied += copied;
            if answered {
                for stamp in rest.into_iter().rev() {
                    f.wanted.push_front(stamp);
                }
            }
        }
    }
    next_later(state, peer, tx);
}
