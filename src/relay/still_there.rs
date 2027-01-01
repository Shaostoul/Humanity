//! Whether somebody is still there at the other end of a connection that has gone quiet (2026-12-31, docs/design/flood-defense.md section 25).
//!
//! A line can die without either end hearing of it: a laptop is shut, a router forgets it, something between cuts it and tells one side
//! only. A server that says nothing on it never finds out, and whoever was there stays on the list of who is here, in their call and
//! standing in the shared world, until a write at last fails: a quarter of an hour, or a day.
//!
//! So each connection is asked once it has said nothing for a while (a WebSocket ping, which every app and browser answers by itself), and
//! closed when nothing at all comes back. The pings the crowd sends whoever is in the shared world (world_room.rs) count as asking too. The
//! desktop app asks from its side as well (src/net/ws_client.rs), so a line in use is hardly ever asked from here.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// `quiet_ask_secs` and `quiet_answer_secs` in data/server-config.json.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules {
    /// How long a connection may say nothing before it is asked.
    pub ask: Duration,
    /// How long it then has to say anything at all.
    pub answer: Duration,
}

/// A minute each: some routers, and some services that stand before a server, drop a line that was quiet for under two.
pub const SHIPPED_SECS: u64 = 60;
/// Less than this would close the connections of people whose line stalls for a moment.
const LEAST_SECS: u64 = 10;

impl Rules {
    pub fn of(config: &serde_json::Value) -> Self {
        let secs = |name: &str| Duration::from_secs(config.get(name).and_then(|v| v.as_u64()).unwrap_or(SHIPPED_SECS).max(LEAST_SECS));
        Rules { ask: secs("quiet_ask_secs"), answer: secs("quiet_answer_secs") }
    }

    /// How often a connection is looked at.
    pub fn every(&self) -> Duration {
        self.ask.min(self.answer) / 4
    }
}

#[derive(Debug, PartialEq)]
pub enum Look {
    Fine,
    Ask,
    Gone,
}

/// One connection: when it last said anything, and since when it owes an answer.
pub struct Line {
    rules: Rules,
    opened: Instant,
    /// Milliseconds since `opened`.
    heard: AtomicU64,
    /// The same, and one more; 0 while nothing is asked.
    asked: AtomicU64,
}

impl Line {
    pub fn new(rules: Rules, now: Instant) -> Self {
        Line { rules, opened: now, heard: AtomicU64::new(0), asked: AtomicU64::new(0) }
    }

    fn ms(&self, now: Instant) -> u64 {
        now.saturating_duration_since(self.opened).as_millis() as u64
    }

    /// Something came from them, whatever it was.
    pub fn heard(&self, now: Instant) {
        self.heard.store(self.ms(now), Relaxed);
        self.asked.store(0, Relaxed);
    }

    /// A ping went out. One that is still waiting for its answer keeps its time.
    pub fn asked(&self, now: Instant) {
        let _ = self.asked.compare_exchange(0, self.ms(now) + 1, Relaxed, Relaxed);
    }

    pub fn look(&self, now: Instant) -> Look {
        let now = self.ms(now);
        let (ask, answer) = (self.rules.ask.as_millis() as u64, self.rules.answer.as_millis() as u64);
        let quiet = now.saturating_sub(self.heard.load(Relaxed));
        match self.asked.load(Relaxed) {
            // Nobody can be asked while what was said before waits for a line that takes nothing: silence that long says the same.
            0 if quiet >= ask + answer => Look::Gone,
            0 if quiet >= ask => Look::Ask,
            0 => Look::Fine,
            since if now.saturating_sub(since - 1) >= answer => Look::Gone,
            _ => Look::Fine,
        }
    }

    /// Ends when nobody is there any more.
    pub async fn gone(&self) {
        let mut look = tokio::time::interval(self.rules.every());
        loop {
            look.tick().await;
            if self.look(Instant::now()) == Look::Gone {
                return;
            }
        }
    }
}

#[cfg(test)]
#[path = "still_there_tests.rs"]
mod tests;
