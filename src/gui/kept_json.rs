//! A JSON data file a page reads, read again whenever the file's modified time changes (written
//! 2026-12-17 for the Humanity row's pages: the Roadmap, Rules and Humanity pages read their words
//! and lists from `data/` this way, each once rather than as three copies of the same twenty lines).
//!
//! Moddable with a text editor (CLAUDE.md): an edit saved in Notepad shows on the next frame. The
//! reuse rule: what was read is kept only while the modified time matches (`reuse::keeps`), and with
//! the "turn off all reuse" switch off the file is read again every time. A file that cannot be read
//! or parsed gives None and a warning naming it, so the page can say so instead of drawing nothing.

use serde::de::DeserializeOwned;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// One data file, as a `static` of the page that reads it. Each such static is a reuse site and says
/// so in its comment, as tests/reuse_switch_lint.rs asks.
pub struct KeptJson<T> {
    /// The data folder's file, as `data_dir().join(path)`.
    path: &'static str,
    /// The file's modified time when it was read, and what it gave.
    kept: Mutex<(Option<SystemTime>, Option<Arc<T>>)>,
}

impl<T: DeserializeOwned> KeptJson<T> {
    pub const fn new(path: &'static str) -> Self {
        KeptJson { path, kept: Mutex::new((None, None)) }
    }

    /// The file's contents, read again when its modified time changed (or every time, with the
    /// reuse switch off); None when it cannot be read or parsed.
    pub fn get(&self) -> Option<Arc<T>> {
        let path = humanity_core::storage::data_dir().join(self.path);
        let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        let mut k = self.kept.lock().ok()?;
        if mtime.is_some_and(|m| humanity_core::reuse::keeps(k.0, m, humanity_core::reuse::enabled())) {
            return k.1.clone();
        }
        let read = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|s| serde_json::from_str::<T>(&s).map_err(|e| e.to_string()));
        let got = match read {
            Ok(v) => Some(Arc::new(v)),
            Err(e) => {
                log::warn!("{} was not read: {e}", path.display());
                None
            }
        };
        *k = (mtime, got.clone());
        got
    }
}
