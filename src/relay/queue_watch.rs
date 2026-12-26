//! How far behind the slowest connection is, and how often one fell so far that it missed something (2026-12-24,
//! docs/design/flood-defense.md section 20). What is said to a connection waits in its mailbox (post.rs), and when more waits than it
//! holds the oldest goes. Until this nobody could see that but in the log.
//! Shown to the owner in Server Settings, System health, and on the app's page Servers you run.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const HOUR: Duration = Duration::from_secs(3_600);
/// More in an hour than this are shown as this many: it only has to say that something is wrong.
const MOST: usize = 10_000;

#[derive(Debug)]
pub struct QueueWatch {
    /// How many messages wait for one connection at the most.
    pub size: usize,
    skips: Mutex<VecDeque<Instant>>,
}

impl QueueWatch {
    pub fn new(size: usize) -> Self {
        QueueWatch { size, skips: Mutex::default() }
    }

    /// A connection was too far behind and missed messages.
    pub fn skipped(&self, now: Instant) {
        let mut skips = self.skips.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        while skips.len() >= MOST || skips.front().is_some_and(|at| now.saturating_duration_since(*at) >= HOUR) {
            skips.pop_front();
        }
        skips.push_back(now);
    }

    /// `behind`: how many wait now for the connection that is furthest behind (post.rs `furthest_behind`).
    pub fn summary(&self, behind: usize, now: Instant) -> serde_json::Value {
        let skips = self.skips.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let skips = skips.iter().filter(|at| now.saturating_duration_since(**at) < HOUR).count();
        serde_json::json!({ "behind": behind, "size": self.size, "skips": skips })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::flood::key_id;
    use crate::relay::post::{Most, Post};
    use crate::relay::relay::RelayMessage;

    /// THE OWNER SEES HOW FAR BEHIND THE SLOWEST CONNECTION IS, by real mailboxes: one that is read and one that is not; and a skip
    /// is told of for an hour.
    #[tokio::test]
    async fn the_slowest_reader_and_the_hours_skips_are_told() {
        let post = Post::new(Most { messages: 100, bytes: 1 << 20 });
        let (quick, _slow) = (post.open(key_id("quick")), post.open(key_id("slow")));
        let watch = QueueWatch::new(100);
        let now = Instant::now();
        for _ in 0..60 {
            post.send(RelayMessage::Resync);
            quick.next().await;
        }
        assert_eq!(watch.summary(post.furthest_behind(), now), serde_json::json!({ "behind": 60, "size": 100, "skips": 0 }));
        (0..60).for_each(|_| post.send(RelayMessage::Resync));
        assert_eq!(post.furthest_behind(), watch.size, "never more than it holds");
        watch.skipped(now);
        watch.skipped(now + Duration::from_secs(1_800));
        assert_eq!(watch.summary(0, now + Duration::from_secs(1_800))["skips"], 2);
        assert_eq!(watch.summary(0, now + Duration::from_secs(3_700))["skips"], 1, "the first is more than an hour ago");
    }
}
