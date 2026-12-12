//! File watcher — monitors the data directory for changes via notify.
//!
//! It only reports which files changed. What a change rebuilds is the engine's
//! (engine/hot_reload_gates.rs: the registries through engine/registry_reload.rs, and an explicit
//! list of other files); a file nothing there names is read at start only.
//!
//! It also watches single files OUTSIDE the data folder that the running game reads again when a
//! person saves them (`watch_file`, 2026-12-08: the person's own keybinds.toml beside their
//! settings, edited in Notepad while the game runs). One watcher for both, so there is one place
//! changes come from and one poll per frame.

use std::path::PathBuf;
use std::sync::mpsc;

/// Watches the data directory and reports changed file paths.
pub struct FileWatcher {
    watcher: notify::RecommendedWatcher,
    change_rx: mpsc::Receiver<PathBuf>,
    data_dir: PathBuf,
    /// Files outside the data folder, each with the name a change to it is reported by.
    extra: Vec<(PathBuf, String)>,
}

impl FileWatcher {
    /// Start watching the given directory recursively.
    pub fn new(data_dir: PathBuf) -> Result<Self, String> {
        use notify::{RecursiveMode, Watcher};

        let (tx, rx) = mpsc::channel();

        let sender = tx;
        let mut watcher = notify::recommended_watcher(
            move |res: Result<notify::Event, notify::Error>| {
                if let Ok(event) = res {
                    // Only care about modifications and creates
                    use notify::EventKind;
                    match event.kind {
                        EventKind::Modify(_) | EventKind::Create(_) => {
                            for path in event.paths {
                                let _ = sender.send(path);
                            }
                        }
                        _ => {}
                    }
                }
            },
        )
        .map_err(|e| format!("Failed to create file watcher: {e}"))?;

        watcher
            .watch(&data_dir, RecursiveMode::Recursive)
            .map_err(|e| format!("Failed to watch {}: {e}", data_dir.display()))?;

        log::info!("FileWatcher: watching {}", data_dir.display());

        Ok(Self {
            watcher,
            change_rx: rx,
            data_dir,
            extra: Vec::new(),
        })
    }

    /// Also watch `file`, outside the data folder, and report a change to it as `report_as`. The
    /// folder it sits in is watched (not recursively), so the file may not exist yet, and a save
    /// that writes a new file and renames it over the old one (Notepad++, our own writes) is seen.
    /// Every other file in that folder is ignored.
    ///
    /// ONE PLACE PER NAME (the seam review, 2026-12-09): watching a file under a name already watched
    /// elsewhere MOVES the watch (the first-boot chooser's Portable moves the key file beside the exe),
    /// and the old folder's watch goes when no other watched file is in it, so a save to the old place
    /// is no longer reported as the file.
    pub fn watch_file(&mut self, file: &std::path::Path, report_as: &str) -> Result<(), String> {
        use notify::{RecursiveMode, Watcher};
        let dir = file.parent().ok_or_else(|| format!("{} has no folder", file.display()))?;
        let _ = std::fs::create_dir_all(dir);
        if let Some(at) = self.extra.iter().position(|(_, name)| name == report_as) {
            let (old, _) = self.extra.remove(at);
            if let Some(old_dir) = old.parent() {
                if old_dir != dir && !self.extra.iter().any(|(f, _)| f.parent() == Some(old_dir)) {
                    let _ = self.watcher.unwatch(old_dir);
                }
            }
            log::info!("FileWatcher: no longer watching {}", old.display());
        }
        if !self.extra.iter().any(|(f, _)| f.parent() == Some(dir)) {
            self.watcher
                .watch(dir, RecursiveMode::NonRecursive)
                .map_err(|e| format!("Failed to watch {}: {e}", dir.display()))?;
        }
        self.extra.push((file.to_path_buf(), report_as.to_string()));
        log::info!("FileWatcher: also watching {}", file.display());
        Ok(())
    }

    /// Poll for changed files. Returns relative paths from the data directory.
    /// Call once per frame (or periodically) to check for changes.
    pub fn poll_changes(&self) -> Vec<String> {
        let mut changed = Vec::new();
        while let Ok(path) = self.change_rx.try_recv() {
            // A watched file outside the data folder: reported by its own name.
            if let Some((_, name)) = self.extra.iter().find(|(f, _)| same_file(f, &path)) {
                if !changed.contains(name) {
                    changed.push(name.clone());
                }
                continue;
            }
            // Convert to relative path from data directory
            if let Ok(relative) = path.strip_prefix(&self.data_dir) {
                if let Some(rel_str) = relative.to_str() {
                    // Normalize path separators
                    let normalized = rel_str.replace('\\', "/");
                    if !changed.contains(&normalized) {
                        changed.push(normalized);
                    }
                }
            }
        }
        changed
    }
}

/// The same file, as the watcher reports it: the same name in the same folder, the name compared
/// without case on Windows (whose file names ignore it).
fn same_file(watched: &std::path::Path, reported: &std::path::Path) -> bool {
    let name = |p: &std::path::Path| p.file_name().map(|n| n.to_string_lossy().to_string());
    let same_name = match (name(watched), name(reported)) {
        (Some(a), Some(b)) if cfg!(windows) => a.eq_ignore_ascii_case(&b),
        (Some(a), Some(b)) => a == b,
        _ => false,
    };
    let folder = |p: &std::path::Path| p.parent().map(|d| d.canonicalize().unwrap_or_else(|_| d.to_path_buf()));
    same_name && folder(watched) == folder(reported)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Poll until something is reported, or five seconds pass.
    fn poll_for(w: &FileWatcher) -> Vec<String> {
        let start = std::time::Instant::now();
        loop {
            let got = w.poll_changes();
            if !got.is_empty() || start.elapsed() > std::time::Duration::from_secs(5) {
                return got;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }

    /// A FILE OUTSIDE THE DATA FOLDER IS REPORTED BY ITS NAME when it is written, and another
    /// file in its folder is not (the person's keybinds.toml beside config.json, 2026-12-08).
    #[test]
    fn a_watched_file_outside_the_data_folder_is_reported_by_its_name() {
        let dir = crate::test_temp::dir("watch-file");
        let data = dir.join("data");
        let settings = dir.join("settings");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(&settings).unwrap();
        let mut w = FileWatcher::new(data.clone()).unwrap();
        w.watch_file(&settings.join("keybinds.toml"), "<settings>/keybinds.toml").unwrap();
        std::fs::write(settings.join("config.json"), "{}").unwrap();
        std::fs::write(settings.join("keybinds.toml"), "[movement]\n").unwrap();
        let got = poll_for(&w);
        assert_eq!(got, vec!["<settings>/keybinds.toml".to_string()], "what the watcher reported");
    }
}
