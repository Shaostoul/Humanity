//! Hot-reload coordinator — watches data files and reports which changed.
//!
//! On native: polls FileWatcher each frame for changed files and hands them to the engine, which
//! invalidates the AssetManager's cache entries and runs the rebuild each file asks for
//! (engine/hot_reload_gates.rs: the registries, through engine/registry_reload.rs, and an explicit
//! list of other files; a file nothing there names is read at start only, docs/design/hot-reload.md).
//! On WASM: hot-reload is not
//! supported (data fetched from server). Since the crate split's rung 0 (2026-10-31) this module
//! is the core's and reaches nothing above it: the gates that rebuild the engine's state moved to
//! the engine (part B; the watcher had come down from the renderer in part A).

pub mod data_store;
/// The data folder's file watcher (notify): here since the crate split's rung 0, beside the
/// coordinator that polls it (it was `assets::watcher`).
#[cfg(feature = "native")]
pub mod watcher;

#[cfg(feature = "native")]
use watcher::FileWatcher;

/// Coordinates hot-reload between file watcher and asset manager.
pub struct HotReloadCoordinator {
    #[cfg(feature = "native")]
    watcher: Option<FileWatcher>,
    /// Since when `look` looks for saves, and what it found that `poll` has not handed on.
    #[cfg(feature = "native")]
    data_dir: std::path::PathBuf,
    #[cfg(feature = "native")]
    looked: std::time::SystemTime,
    #[cfg(feature = "native")]
    found: Vec<String>,
}

impl HotReloadCoordinator {
    /// Create a new coordinator. On native, starts watching the data directory.
    #[cfg(feature = "native")]
    pub fn new(data_dir: &std::path::Path) -> Self {
        let watcher = match FileWatcher::new(data_dir.to_path_buf()) {
            Ok(w) => Some(w),
            Err(e) => {
                log::warn!("Hot-reload disabled: {e}");
                None
            }
        };
        Self { watcher, data_dir: data_dir.to_path_buf(), looked: std::time::SystemTime::now(), found: Vec::new() }
    }

    /// Look through the data folder for every file saved since the start, or since the last look, and hand them on with the next
    /// `poll` as the watcher's own reports: what "Reload data files now" does (2026-12-26). For a folder that says nothing of its saves,
    /// as Windows' does of what lies behind a link to another folder.
    #[cfg(feature = "native")]
    pub fn look(&mut self) -> Vec<String> {
        // A disk's clock runs up to some hundredths of a second behind.
        let since = self.looked - std::time::Duration::from_millis(100);
        self.looked = std::time::SystemTime::now();
        let mut saved = Vec::new();
        saved_since(&self.data_dir, "", since, &mut saved);
        saved.sort();
        self.found.extend(saved.iter().cloned());
        saved
    }

    /// Nothing is watched, and nothing looked for (WASM).
    #[cfg(feature = "wasm")]
    pub fn look(&mut self) -> Vec<String> {
        Vec::new()
    }

    /// Also report changes to `file`, outside the data folder, as `report_as` (the person's own
    /// keybinds.toml, 2026-12-08: `FileWatcher::watch_file`). A coordinator whose watcher did not
    /// start reports nothing, as for the data folder.
    #[cfg(feature = "native")]
    pub fn watch_file(&mut self, file: &std::path::Path, report_as: &str) {
        if let Some(w) = self.watcher.as_mut() {
            if let Err(e) = w.watch_file(file, report_as) {
                log::warn!("Hot-reload: {e}");
            }
        }
    }

    /// Is the data folder being watched? (false when the watcher did not start: then nothing is
    /// reported, and Settings > Data says a save needs its Reload button, 2026-12-11.)
    #[cfg(feature = "native")]
    pub fn watching(&self) -> bool {
        self.watcher.is_some()
    }

    /// Create a no-op coordinator (WASM).
    #[cfg(feature = "wasm")]
    pub fn new() -> Self {
        Self {}
    }

    /// Poll for file changes. Call once per frame. Returns the changed file paths, relative to
    /// the data directory, for the caller to invalidate in the asset manager and to log
    /// (engine/hot_reload_gates.rs `poll_and_apply`). It used to take the asset manager and invalidate them itself; since the
    /// crate split's rung 0 it only reports, so this coordinator does not name the renderer's
    /// `AssetManager`.
    #[cfg(feature = "native")]
    pub fn poll(&mut self) -> Vec<String> {
        let mut changed = self.watcher.as_ref().map_or_else(Vec::new, FileWatcher::poll_changes);
        for file in self.found.drain(..) {
            if !changed.contains(&file) {
                changed.push(file);
            }
        }
        changed
    }

    /// No-op poll for WASM.
    #[cfg(feature = "wasm")]
    pub fn poll(&mut self) -> Vec<String> {
        Vec::new()
    }
}

/// Every file under `dir` (`rel` from the data folder, links followed) saved after `since`.
#[cfg(feature = "native")]
fn saved_since(dir: &std::path::Path, rel: &str, since: std::time::SystemTime, saved: &mut Vec<String>) {
    // A link back to a folder above it would go round for ever.
    if rel.matches('/').count() > 12 {
        return;
    }
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (path, rel) = (entry.path(), format!("{rel}{}", entry.file_name().to_string_lossy()));
        let Ok(is) = std::fs::metadata(&path) else { continue };
        if is.is_dir() {
            saved_since(&path, &format!("{rel}/"), since, saved);
        } else if is.modified().is_ok_and(|at| at > since) {
            saved.push(rel);
        }
    }
}

#[cfg(all(test, feature = "native"))]
mod tests {
    use super::*;

    /// ASKED BY HAND, EVERY SAVED FILE IS FOUND, however deep and whether or not the folder's own reports came: once, by the name the
    /// watcher gives it, and handed on with the next poll. (A saved data/marks/paths.ron behind a linked folder was never read again.)
    ///
    /// Seen red (2026-12-26) with the folders' names run together: `left: ["marksdeepnew.ron", "markspaths.ron"]`, `right:
    /// ["marks/deep/new.ron", "marks/paths.ron"]`.
    #[test]
    fn a_look_finds_what_was_saved() {
        let root = crate::test_temp::dir("a_look");
        let data = root.join("data");
        std::fs::create_dir_all(data.join("marks/deep")).unwrap();
        for file in ["items.csv", "marks/paths.ron", "marks/deep/old.ron"] {
            std::fs::write(data.join(file), "was").unwrap();
        }
        let wait = || std::thread::sleep(std::time::Duration::from_millis(400));
        wait();
        let mut watch = HotReloadCoordinator { watcher: None, data_dir: data.clone(), looked: std::time::SystemTime::now(), found: Vec::new() };
        assert_eq!(watch.look(), Vec::<String>::new(), "nothing was saved");
        std::fs::write(data.join("marks/paths.ron"), "is").unwrap();
        std::fs::write(data.join("marks/deep/new.ron"), "is").unwrap();
        let both = vec!["marks/deep/new.ron".to_string(), "marks/paths.ron".to_string()];
        assert_eq!(watch.look(), both);
        assert_eq!(watch.poll(), both, "the next poll hands them on");
        assert_eq!(watch.poll(), Vec::<String>::new(), "once");
        wait();
        assert_eq!(watch.look(), both, "a look goes back to a little before the last one");
        wait();
        assert_eq!(watch.look(), Vec::<String>::new(), "and no further");
    }
}
