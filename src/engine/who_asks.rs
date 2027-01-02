//! "Who asks for memory?", answered by the running game: drop `debug/memory_request.json` = `{"pictures": 20}` while it runs. For that
//! many pictures every request of the main thread is noted by the calls it came from (humanity_core::heap_sites says how and why), then
//! `debug/memory_done.json` tells `{"ok": true, "pictures", "file"}` and the named file holds the notes. While it notes, a picture takes
//! several times as long; what it counts stays the same. scripts/who-asks-for-memory.js asks, names the places and makes the list.

use crate::engine::ipc::{take_request_text, write_done_atomically};
use humanity_core::heap_sites;

/// How many pictures the request's text asks for: 20 where it says nothing, never more than 300.
fn pictures(text: &str) -> u32 {
    let asked = serde_json::from_str::<serde_json::Value>(text).ok().and_then(|v| v["pictures"].as_u64());
    asked.unwrap_or(20).clamp(1, 300) as u32
}

/// Called once a picture, beside the other requests (engine/frame_dev_ipc.rs).
pub(crate) fn poll() {
    const NOTES: &str = "debug/memory_asked.txt";
    if let Some(notes) = heap_sites::picture() {
        let n = notes.split(' ').nth(1).and_then(|n| n.parse::<u32>().ok());
        let ok = std::fs::write(NOTES, notes).is_ok();
        write_done_atomically("debug/memory_done.json", &serde_json::json!({"ok": ok, "pictures": n, "file": NOTES}));
    }
    if let Some(text) = take_request_text(std::path::Path::new("debug/memory_request.json")) {
        heap_sites::begin(pictures(&text));
    }
}

#[cfg(test)]
mod tests {
    /// An empty file asks for twenty pictures, a wild number for as many as one sitting may take.
    #[test]
    fn a_request_says_how_many_pictures() {
        assert_eq!([super::pictures(""), super::pictures("{\"pictures\": 5}"), super::pictures("{\"pictures\": 9000}"), super::pictures("{\"pictures\": 0}")], [20, 5, 300, 1]);
    }
}
