//! How long each server has asked this app to wait before it reads a conversation again
//! (BUG-612, 2026-12-21). The relay gives each address an allowance for signed reads of a
//! conversation: a room's messages, reactions and pins, and a private group's log, roster and keys
//! (src/relay/ip_limit.rs, `Class::ChatRead`). Past it, it answers 429 with `Retry-After`, and each
//! request sent before that is over makes the wait longer, for every device behind the address (the
//! operator's website chat stood empty on 2026-12-20 because his desktop app kept asking, BUG-590).
//! So the wait is kept here, by server, for every such read this app makes (net/chat_read.rs,
//! net/api_v2.rs `group_read`), and until it is over they are refused here, unsent. In memory only.
//! The website waits as long: web/chat/chat-room-history.js `roomRetryAfter`.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// When each server's wait is over, by its address up to `/api/`.
static UNTIL: Mutex<BTreeMap<String, Instant>> = Mutex::new(BTreeMap::new());

fn origin(url: &str) -> String {
    url.split("/api/").next().unwrap_or(url).trim_end_matches('/').to_lowercase()
}

/// How long the server at `url` (its address, or any address under its `/api/`) still wants this app
/// to wait; None when it has not asked, or the wait is over.
pub fn held(url: &str) -> Option<Duration> {
    let mut until = UNTIL.lock().unwrap_or_else(|e| e.into_inner());
    let at = origin(url);
    let left = until.get(&at)?.checked_duration_since(Instant::now()).filter(|d| !d.is_zero());
    if left.is_none() {
        until.remove(&at);
    }
    left
}

/// Take a server's answer to such a read: a 429 holds the next ones for its `Retry-After`, at least
/// a second and at most a minute, five seconds when it names none.
pub fn note(url: &str, resp: &crate::net::http::Response) {
    if resp.status().as_u16() != 429 {
        return;
    }
    let secs = crate::net::http::header(resp, "Retry-After").and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(5).clamp(1, 60);
    UNTIL.lock().unwrap_or_else(|e| e.into_inner()).insert(origin(url), Instant::now() + Duration::from_secs(secs));
}

/// A test ends a server's wait here, instead of sleeping through it.
#[cfg(test)]
pub(crate) fn end_for_tests(url: &str) {
    UNTIL.lock().unwrap_or_else(|e| e.into_inner()).remove(&origin(url));
}
