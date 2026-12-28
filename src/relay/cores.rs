//! How many of the computer's processor cores the server uses (operator, 2026-12-26: "Why not max on 1 core on all cores?"):
//! every one there is, each with as much as it can take. Whoever runs a server beside their own work on their own computer
//! holds some back (`cores_held_back` in data/server-config.json, 0 as shipped).
//!
//! The server's one runtime has a thread for each core it uses, and everything shares them: connections, the shared world's
//! beats (crowd/turns.rs has as many workers), files. So this is the one number.

use std::io;
use std::path::Path;

use tokio::runtime::{Builder, Runtime};

/// The cores used of the `there` are, with `held_back` of them left alone: always one.
fn used(there: usize, held_back: u64) -> usize {
    there.saturating_sub(usize::try_from(held_back).unwrap_or(usize::MAX)).max(1)
}

/// What the settings in `data`, the folder relay.rs reads them from too, hold back. A file that is not there or does not read holds back none.
fn held_back(data: &Path) -> u64 {
    let read = std::fs::read(data.join("server-config.json")).ok();
    read.and_then(|text| serde_json::from_slice::<serde_json::Value>(&text).ok()?["cores_held_back"].as_u64()).unwrap_or(0)
}

/// What the server runs on.
pub fn runtime() -> io::Result<Runtime> {
    let there = std::thread::available_parallelism().map_or(1, |n| n.get());
    let used = used(there, held_back(Path::new("data")));
    Builder::new_multi_thread().worker_threads(used).enable_all().build()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every core there is, unless some are held back, and never none. Seen red 2026-12-26 with the number not read: 8 of 8.
    #[test]
    fn every_core_is_used_but_those_held_back() {
        assert_eq!([used(4, 0), used(8, 2), used(4, 4), used(1, 9)], [4, 6, 1, 1]);
        let dir = humanity_core::test_temp::dir("cores_held_back");
        assert_eq!(held_back(dir.path()), 0, "no file");
        std::fs::write(dir.path().join("server-config.json"), r#"{ "cores_held_back": 2 }"#).unwrap();
        assert_eq!(used(8, held_back(dir.path())), 6);
        let shipped = held_back(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        assert_eq!(shipped, 0, "a server uses every core it finds");
    }
}
