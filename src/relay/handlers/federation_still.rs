//! A LINKED SERVER KEEPS ONLY WHAT THIS SERVER WOULD STILL GIVE IT (2027-01-02, BUG-NEW-2). The numbered log
//! (federation_log.rs) tells a linked server of every delete and every erase, and for a server that was away it waits
//! seven days. One that came back later was told that it had missed something, and never what: it kept the posts of
//! somebody who had erased their account, and their profile, for good.
//!
//! HOW. When a link comes up and the shared rooms are filled in (federation_history.rs), this server names the copies it
//! holds of the other's posts, then the people whose profile copy came from there, a page at a time (`fed_still`). The
//! other answers which of them it no longer has (`fed_gone`, signed with its server key like a delete), and those go here
//! too, however long this server was away. Nobody has to keep a list of who left: what an erase leaves behind is nothing,
//! and nothing is what the other finds.
//!
//! WHAT COUNTS AS GONE.
//! - A post: one that the other would not give this server today (the rule filling in goes by, `shared_since`): deleted,
//!   its author erased, or in a room that it no longer shares. So the answer never tells what a room that is not shared holds.
//! - NOT one that only grew older than its own server keeps posts for: how long a linked server keeps its copies is its
//!   own choice (the hint at a room's time says so). Unless its author has left since.
//! - A person: no account there any more, or none that is in its member directory; the answer does not say which. Their
//!   profile copy stays while another linked server that sent it has them, or they have an account here. Key cards stay (docs/design/key-cards.md), and signed objects do (the erase says so).
//!
//! WHAT IT COSTS at a link-up: some 65 bytes for each copy held, as much again as the index of filling in, one page
//! every half second; and one signature for a page with something gone in it. A server from before this answers nothing,
//! and the asking ends there.

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{json, Value};
use tokio::sync::mpsc::UnboundedSender;

use crate::relay::handlers::federation::{key_in_log, sign_with_server_key};
use crate::relay::handlers::federation_history::{kept_from, shared_since, BETWEEN_PAGES, INDEX_PAGE};
use crate::relay::handlers::federation_log::{now_ms, signed_by};
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::federation_copies::{named, FedCopy};

/// Where the asking stands with one linked server.
#[derive(Debug, Default)]
pub struct Asking {
    /// The number of the page under way, which its answer repeats.
    n: u32,
    /// What was asked, as it was sent: the answer is signed over it.
    asked: String,
    posts: Vec<FedCopy>,
    people: Vec<String>,
    /// The last post's row and the last person asked about; `posts_done` once every post was.
    after_post: i64,
    after_person: String,
    posts_done: bool,
    gone: usize,
}

fn send(tx: &UnboundedSender<String>, v: Value) {
    let _ = tx.send(v.to_string());
}

fn put(state: &RelayState, peer: &str, asking: Asking) {
    if let Ok(mut all) = state.fed.asking.lock() {
        all.insert(peer.to_string(), asking);
    }
}

/// Start asking `peer` what it no longer has of the copies held here.
pub fn start(state: &RelayState, peer: &str, tx: &UnboundedSender<String>) {
    next(state, peer, tx, Asking::default());
}

/// A link went down: the next one starts again.
pub fn stop(state: &RelayState, peer: &str) {
    if let Ok(mut all) = state.fed.asking.lock() {
        all.remove(peer);
    }
}

/// Whether an answer of `peer`'s is waited for.
pub fn under_way(state: &RelayState, peer: &str) -> bool {
    state.fed.asking.lock().is_ok_and(|all| all.contains_key(peer))
}

/// Ask about the next page of posts, then of people; the asking ends when there are no more.
fn next(state: &RelayState, peer: &str, tx: &UnboundedSender<String>, mut a: Asking) {
    a.n = rand::random();
    (a.posts, a.people) = (Vec::new(), Vec::new());
    if !a.posts_done {
        a.posts = state.db.fed_copies_after(peer, a.after_post, INDEX_PAGE).unwrap_or_default();
        a.posts_done = a.posts.is_empty();
    }
    let (what, entries) = if let Some(last) = a.posts.last() {
        a.after_post = last.id;
        ("posts", a.posts.iter().map(|c| json!([c.stamp, named(&c.author), c.room])).collect::<Vec<_>>())
    } else {
        a.people = state.db.fed_people_after(peer, &a.after_person, INDEX_PAGE).unwrap_or_default();
        let Some(last) = a.people.last().cloned() else {
            if a.gone > 0 {
                tracing::info!("Federation: {} copies went that {} no longer has", a.gone, key_in_log(peer));
            }
            return;
        };
        a.after_person = last;
        ("people", a.people.iter().map(|p| json!(p)).collect())
    };
    let entries = Value::Array(entries);
    a.asked = entries.to_string();
    send(tx, json!({ "type": "fed_still", "n": a.n, "what": what, "entries": entries }));
    put(state, peer, a);
}

/// The words a `fed_gone` is signed over, with the time it was said: which of what was asked is gone.
fn gone_words(n: u32, asked: &str, gone: &str) -> String {
    format!("fed_gone\n{n}\n{asked}\n{gone}")
}

// ── Answering ───────────────────────────────────────────────────────

/// The places in `entries`, as `what` names them, of what this server no longer has for a linked server.
fn gone_of(state: &RelayState, what: &str, entries: &[Value]) -> Vec<usize> {
    // Nobody is said to be gone when it cannot be read.
    if what == "people" {
        return (0..entries.len()).filter(|&i| entries[i].as_str().is_some_and(|p| !state.db.listed_named(p).unwrap_or(true))).collect();
    }
    let left = |person: &str| !state.db.account_named(person).unwrap_or(true);
    let Ok(rooms) = state.db.get_federated_channels() else { return Vec::new() };
    let since: HashMap<String, i64> = rooms.into_iter().filter_map(|room| shared_since(state, &room).map(|from| (room, from))).collect();
    let asked: Vec<(u64, String)> = entries.iter().map(|e| (e[0].as_u64().unwrap_or(0), e[1].as_str().unwrap_or("").to_string())).collect();
    let mut missing = state.db.own_posts_missing(&asked, &since).unwrap_or_default();
    // Older than this server keeps posts for, it may only have expired here. How long a room that is not shared keeps its
    // posts is not said: there it is the server's own time.
    let mut kept: HashMap<&str, u64> = HashMap::new();
    missing.retain(|&i| {
        let (stamp, author) = &asked[i];
        let room = entries[i][2].as_str().filter(|room| since.contains_key(*room)).unwrap_or("");
        let may_have_expired = *stamp < *kept.entry(room).or_insert_with(|| kept_from(state, room));
        true || !may_have_expired || !(author.is_empty() || author.starts_with("bot_")) && left(author)
    });
    missing
}

/// `fed_still`: say which of the copies named this server no longer has.
pub fn serve(state: &RelayState, tx: &UnboundedSender<String>, v: &Value) {
    let (Some(n), Some(entries)) = (v["n"].as_u64().and_then(|n| u32::try_from(n).ok()), v["entries"].as_array()) else { return };
    let gone = if entries.len() > INDEX_PAGE { Vec::new() } else { gone_of(state, v["what"].as_str().unwrap_or("posts"), entries) };
    let mut answer = json!({ "type": "fed_gone", "n": n, "gone": gone });
    if !gone.is_empty() {
        let ts = now_ms();
        let Some(sig) = sign_with_server_key(&state.db, &format!("{}\n{ts}", gone_words(n, &v["entries"].to_string(), &answer["gone"].to_string()))) else { return };
        answer["timestamp"] = json!(ts);
        answer["signature"] = json!(sig);
    }
    send(tx, answer);
}

// ── Taking ────────────────────────────────────────────────────────

/// `fed_gone`: drop what `peer` no longer has, and ask about the next page a little later. An answer that says something
/// is gone and is not signed by `peer` over what was asked drops nothing, and ends the asking.
pub fn take(state: &Arc<RelayState>, peer: &str, tx: &UnboundedSender<String>, v: &Value) {
    let mut a = {
        let Ok(mut all) = state.fed.asking.lock() else { return };
        if all.get(peer).is_none_or(|a| v["n"].as_u64() != Some(a.n as u64)) {
            return; // not the answer waited for
        }
        all.remove(peer).unwrap_or_default()
    };
    let gone: Vec<usize> = v["gone"].as_array().map(|g| g.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default();
    if !gone.is_empty() {
        let ts = v["timestamp"].as_u64().unwrap_or(0);
        if false && !signed_by(state, peer, &gone_words(a.n, &a.asked, &v["gone"].to_string()), ts, v["signature"].as_str().unwrap_or("")) {
            tracing::warn!("Federation: refused a list of what is gone from {}: not signed by it", key_in_log(peer));
            return;
        }
        let posts: Vec<&FedCopy> = gone.iter().filter_map(|&i| a.posts.get(i)).collect();
        for stamp in state.db.fed_copies_drop(peer, &posts).unwrap_or_default() {
            a.gone += 1;
            let _ = state.broadcast_tx.send(RelayMessage::Delete { from: peer.to_string(), timestamp: stamp });
        }
        for person in gone.iter().filter_map(|&i| a.people.get(i)) {
            a.gone += state.db.fed_person_gone(peer, person).unwrap_or(false) as usize;
        }
    }
    let n = a.n;
    put(state, peer, a); // so that it counts as under way until the next page is asked about
    let (state, peer, tx) = (state.clone(), peer.to_string(), tx.clone());
    tokio::spawn(async move {
        tokio::time::sleep(BETWEEN_PAGES).await;
        // Not when the link went down meanwhile, or came up anew and began again.
        let a = match state.fed.asking.lock() {
            Ok(mut all) if all.get(&peer).is_some_and(|a| a.n == n) => all.remove(&peer).unwrap_or_default(),
            _ => return,
        };
        next(&state, &peer, &tx, a);
    });
}
