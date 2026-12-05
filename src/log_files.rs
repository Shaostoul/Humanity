//! The app's log files and where they are (2026-12-05).
//!
//! Three files in one folder (`log_dir`), each written by lib.rs `init_logging`:
//! - `run.log`: everything the app writes while it runs, from this start on.
//! - `run.prev.log`: the run before this one. As the app starts it moves the last run's run.log
//!   here and begins a new, empty run.log (`start_run_log`). One generation only: the next start
//!   replaces it, so the folder never fills with old logs.
//! - `crash.log`: every panic (its message, where, and a backtrace), appended across runs by the
//!   panic hook. It is never emptied by the app.
//!
//! WHY the previous run is kept. Until 2026-12-05 every start emptied run.log. A person whose app
//! had closed by itself opened it again to send the log ("Send my log", gui/pages/send_log.rs), and
//! the crashed run's log was gone the moment the app came up; the very log a helper needed was the
//! one a restart destroyed. Now it waits in run.prev.log, and Send my log offers it by default.
//!
//! On a phone `init_logging` runs once per PROCESS (BUG-462, lib.rs says why), so a windowed app
//! that takes over a connection started with no window keeps the same run.log, and the log is moved
//! aside only when a new process starts.

use std::path::{Path, PathBuf};

/// This run's log.
pub(crate) const RUN: &str = "run.log";
/// The run before this one: run.log as the last run left it.
pub(crate) const PREVIOUS: &str = "run.prev.log";
/// Every panic, appended across runs.
pub(crate) const CRASH: &str = "crash.log";

/// The logs folder: `%APPDATA%/HumanityOS/logs` on Windows (stable, always writable, findable no
/// matter where the exe runs from), `~/.local/share/...` on unix (on Android HOME is the app's own
/// folder, src/android.rs), else the temp dir. (v0.601)
pub(crate) fn log_dir() -> PathBuf {
    // Portable mode (v0.707): logs travel beside the exe too.
    if let Some(p) = humanity_core::storage::portable_logs_dir() {
        return p;
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("HumanityOS").join("logs")
    } else if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".local").join("share").join("HumanityOS").join("logs")
    } else {
        std::env::temp_dir().join("HumanityOS-logs")
    }
}

/// Begin this run's log in `dir` and return it, open for writing: the last run's run.log becomes
/// run.prev.log first, replacing the one before it.
pub(crate) fn start_run_log(dir: &Path) -> std::io::Result<std::fs::File> {
    let run = dir.join(RUN);
    // std's rename replaces whatever is at the new name, on every platform, so there is never more
    // than one previous run. On a first start there is no run.log to move. A move that fails for
    // any other reason leaves run.log to be emptied below, as every start did before 2026-12-05:
    // this run's log matters more than the last one's.
    let _ = std::fs::rename(&run, dir.join(PREVIOUS));
    std::fs::File::create(&run)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names in the folder, sorted.
    fn names(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        v
    }

    fn write_run(dir: &Path, words: &str) {
        let mut f = start_run_log(dir).expect("start the run's log");
        std::io::Write::write_all(&mut f, words.as_bytes()).unwrap();
    }

    /// A start keeps the last run's log as run.prev.log and begins an empty run.log; the start after
    /// replaces it, so there is only ever one previous run, never a pile.
    #[test]
    fn a_start_keeps_the_last_run_and_only_the_last() {
        let dir = humanity_core::test_temp::dir("log_files_rotate");
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e} (the folder holds {:?})", names(&dir)));

        // The first start ever: nothing to keep.
        write_run(&dir, "first run, then a crash\n");
        assert_eq!(names(&dir), [RUN], "a first start made something besides run.log");

        // The start after it: the crashed run is kept, the new log starts empty.
        let f = start_run_log(&dir).unwrap();
        assert_eq!(read(PREVIOUS), "first run, then a crash\n", "the last run's log was not kept");
        assert_eq!(read(RUN), "", "this run's log did not start empty");
        drop(f);

        // Two more starts: run.prev.log is always the run just before, and nothing stacks up.
        write_run(&dir, "second run\n");
        write_run(&dir, "third run\n");
        assert_eq!(read(PREVIOUS), "second run\n");
        assert_eq!(read(RUN), "third run\n");
        assert_eq!(names(&dir), [RUN, PREVIOUS], "old logs piled up");
    }
}
