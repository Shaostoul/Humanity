//! How far behind the slowest connection is, and how often one fell so far that it missed something (2026-12-24,
//! docs/design/flood-defense.md section 20). Everything the relay sends goes into one queue every connection reads;
//! whoever is more than its length behind skips to what is left of it. Until this nobody could see that but in the log.
//! Shown to the owner in Server Settings, System health, and on the app's page Servers you run.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const HOUR: Duration = Duration::from_secs(3_600);
/// More in an hour than this are shown as this many: it only has to say that something is wrong.
const MOST: usize = 10_000;

#[derive(Debug)]
pub struct QueueWatch {
    /// How many messages the queue holds.
    pub size: usize,
    skips: Mutex<VecDeque<Instant>>,
}

impl QueueWatch {
    /// For a queue made with `capacity` (tokio's broadcast channel rounds it up to a power of two).
    pub fn new(capacity: usize) -> Self {
        QueueWatch { size: capacity.max(1).next_power_of_two(), skips: Mutex::default() }
    }

    /// A connection was too far behind and missed messages.
    pub fn skipped(&self, now: Instant) {
        let mut skips = self.skips.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        while skips.len() >= MOST || skips.front().is_some_and(|at| now.saturating_duration_since(*at) >= HOUR) {
            skips.pop_front();
        }
        skips.push_back(now);
    }

    /// `behind`: the messages in the queue now that somebody has not read yet.
    pub fn summary(&self, behind: usize, now: Instant) -> serde_json::Value {
        let skips = self.skips.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let skips = skips.iter().filter(|at| now.saturating_duration_since(**at) < HOUR).count();
        serde_json::json!({ "behind": behind, "size": self.size, "skips": skips })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::relay::RelayMessage;

    /// THE OWNER SEES HOW FAR BEHIND THE SLOWEST CONNECTION IS, by the real queue: one reader that reads all of it and one
    /// that reads none, which is then too far behind; and a skip is told of for an hour.
    #[tokio::test]
    async fn the_slowest_reader_and_the_hours_skips_are_told() {
        let (tx, mut quick) = tokio::sync::broadcast::channel(100);
        let mut slow = tx.subscribe();
        let watch = QueueWatch::new(100);
        assert_eq!(watch.size, 128, "as many as the queue really holds");
        let now = Instant::now();
        for _ in 0..100 {
            tx.send(RelayMessage::Resync).unwrap();
            quick.recv().await.unwrap();
        }
        assert_eq!(watch.summary(tx.len(), now), serde_json::json!({ "behind": 100, "size": 128, "skips": 0 }));
        for _ in 0..100 {
            tx.send(RelayMessage::Resync).unwrap();
        }
        assert_eq!(tx.len(), watch.size, "never more than it holds");
        assert!(matches!(slow.recv().await, Err(tokio::sync::broadcast::error::RecvError::Lagged(72))));
        watch.skipped(now);
        watch.skipped(now + Duration::from_secs(1_800));
        assert_eq!(watch.summary(0, now + Duration::from_secs(1_800))["skips"], 2);
        assert_eq!(watch.summary(0, now + Duration::from_secs(3_700))["skips"], 1, "the first is more than an hour ago");
    }
}
