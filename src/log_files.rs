//! The app's log files and where they are (2026-12-05).
//!
//! Three files in one folder (`log_dir`), each written by [`init`] here (the app calls it through
//! lib.rs `init_logging`):
//! - `game.log`: everything the app writes while it runs, from this start on.
//! - `game.prev.log`: the run before this one. As the app starts it moves the last run's game.log
//!   here and begins a new, empty game.log (`start_log`). One generation only: the next start
//!   replaces it, so the folder never fills with old logs.
//! - `game-crash.log`: every panic (its message, where, and a backtrace), appended across runs by the
//!   panic hook. It is never emptied by the app.
//!
//! WHY the previous run is kept. Until 2026-12-05 every start emptied game.log. A person whose app
//! had closed by itself opened it again to send the log ("Send my log", gui/pages/send_log.rs), and
//! the crashed run's log was gone the moment the app came up; the very log a helper needed was the
//! one a restart destroyed. Now it waits in game.prev.log, and Send my log offers it by default.
//!
//! THE BASE SERVICE'S OWN THREE (2026-12-15, docs/design/base-service.md): `HumanityOS --background`
//! writes base.log, base.prev.log and base-crash.log in the same folder ([`BASE_LOGS`]), so the two
//! programs never write one file. The logger and the panic hook moved here from lib.rs that day, so
//! both programs set them up the same way; only the app keeps the play journal beside them.
//!
//! On a phone `init_logging` runs once per PROCESS (BUG-462, lib.rs says why), so a windowed app
//! that takes over a connection started with no window keeps the same game.log, and the log is moved
//! aside only when a new process starts.

use std::path::{Path, PathBuf};

/// This run's log.
pub(crate) const RUN: &str = "game.log";
/// The run before this one: game.log as the last run left it.
pub(crate) const PREVIOUS: &str = "game.prev.log";
/// Every panic, appended across runs.
pub(crate) const CRASH: &str = "game-crash.log";

/// One program's three log names: this run's, the run before it, and its panics.
pub(crate) struct LogNames {
    pub run: &'static str,
    pub previous: &'static str,
    pub crash: &'static str,
    /// Whether this program keeps the play journal beside its logs (the app does; the base service
    /// plays nothing).
    pub play_journal: bool,
}

/// The app's (the game's, after the split) logs: game.log, game.prev.log, game-crash.log.
pub(crate) const APP_LOGS: LogNames = LogNames { run: RUN, previous: PREVIOUS, crash: CRASH, play_journal: true };

/// The base service's own logs (docs/design/base-service.md, rung 0, 2026-12-15), beside the app's in
/// the same folder, so the two programs never write one file: base.log, base.prev.log, base-crash.log.
/// (Rung 1 renames the app's to game.log and its two, with everything that reads them.)
pub(crate) const BASE_LOGS: LogNames = LogNames { run: "base.log", previous: "base.prev.log", crash: "base-crash.log", play_journal: false };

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

/// Begin this run's log in `dir` under one program's `names` and return it, open for writing: the last
/// run's log (game.log, base.log) becomes the previous one first, replacing the one before it.
pub(crate) fn start_log(dir: &Path, names: &LogNames) -> std::io::Result<std::fs::File> {
    let run = dir.join(names.run);
    // std's rename replaces whatever is at the new name, on every platform, so there is never more
    // than one previous run. On a first start there is no game.log to move. A move that fails for
    // any other reason leaves game.log to be emptied below, as every start did before 2026-12-05:
    // this run's log matters more than the last one's.
    let _ = std::fs::rename(&run, dir.join(names.previous));
    std::fs::File::create(&run)
}

/// Tee writer (v0.601): env_logger pipes every log line here; we write it to the crash-safe log
/// FILE (flushed each line so nothing is lost on a hard crash) AND stderr (visible in a dev/console
/// build). Shared via Arc so the panic hook can append to the same file.
struct LogTee {
    file: std::sync::Arc<std::sync::Mutex<std::fs::File>>,
    /// Warnings and errors also go to the play journal (the app only).
    journal: bool,
}
impl std::io::Write for LogTee {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut f) = self.file.lock() {
            let _ = std::io::Write::write_all(&mut *f, buf);
            let _ = std::io::Write::flush(&mut *f);
        }
        let _ = std::io::Write::write_all(&mut std::io::stderr(), buf);
        // Warnings and errors also go to the play journal's `log` kind (crates/humanity-core/src/play_journal.rs).
        if self.journal {
            humanity_core::play_journal::note_log_bytes(buf);
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        if let Ok(mut f) = self.file.lock() {
            let _ = std::io::Write::flush(&mut *f);
        }
        Ok(())
    }
}

/// Crash-safe logging (v0.601): a file logger at `<logs>/game.log` (tee'd to stderr) PLUS a panic
/// hook that writes the panic message + location + backtrace to the log AND a persistent
/// `game-crash.log` (appended across launches). So when the windowed exe crashes there is NO console
/// to read -- the cause is already on disk. The operator says "it crashed"; I read game.log.
///
/// The run before this one is kept (2026-12-05): each start first moves the last run's game.log
/// to `game.prev.log` (one generation, replaced at the next start), then begins an empty game.log
/// (log_files.rs `start_log`; the folder is log_files.rs `log_dir`). So after a crash and a
/// relaunch the crashed run is game.prev.log, its panic at its end, and "Send my log" offers it
/// (gui/pages/send_log.rs). Until then every start emptied game.log, and the log of a crash was
/// gone the moment the app was opened again to send it.
///
/// Once per process (2026-12-04, BUG-462): on a phone the connection can start with no window
/// after a restart (engine/connection_only.rs), and the windowed app that takes over later in
/// the same process keeps its log, so game.log holds both, in order. The move to game.prev.log
/// happens here too, so only a new process moves the log aside, never the takeover.
///
/// Each program writes its own three files (`names`: the app's game.log, the base service's base.log,
/// docs/design/base-service.md); only the app keeps the play journal. Once per process: the first
/// call's names win.
pub(crate) fn init(names: LogNames) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| init_now(&names));
}

fn init_now(names: &LogNames) {
    let dir = log_dir();
    let _ = std::fs::create_dir_all(&dir);
    let run_path = dir.join(names.run);
    let crash_path = dir.join(names.crash);
    let Ok(file) = start_log(&dir, names) else {
        env_logger::init(); // fall back to plain stderr if the file can't be opened
        return;
    };
    let shared = std::sync::Arc::new(std::sync::Mutex::new(file));
    let journal = names.play_journal;
    let tee = LogTee { file: shared.clone(), journal };
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp_millis()
        // Quiet the DX12/naga shader-source dumps: at info level wgpu_hal
        // logs the ENTIRE generated HLSL for every pipeline (megabytes of
        // formatting during boot, and it buries real log lines).
        .filter_module("wgpu_hal::dx12::device", log::LevelFilter::Warn)
        .filter_module("wgpu_hal::vulkan::instance", log::LevelFilter::Warn)
        .filter_module("naga", log::LevelFilter::Warn)
        .target(env_logger::Target::Pipe(Box::new(tee)))
        .try_init();
    // PANIC HOOK: capture the full panic to disk before the process dies.
    let panic_file = shared.clone();
    let crash = crash_path.clone();
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let bt = std::backtrace::Backtrace::force_capture();
        let body = format!(
            "\n========== PANIC (HumanityOS v{}) ==========\n{}\n{}--- backtrace ---\n{}\n============================================\n",
            env!("CARGO_PKG_VERSION"),
            info,
            crate::crash::front_line(), // the window that says why opens where the game was
            bt
        );
        if let Ok(mut f) = panic_file.lock() {
            let _ = std::io::Write::write_all(&mut *f, body.as_bytes());
            let _ = std::io::Write::flush(&mut *f);
        }
        if let Ok(mut cf) = std::fs::OpenOptions::new().create(true).append(true).open(&crash) {
            let _ = std::io::Write::write_all(&mut cf, body.as_bytes());
            let _ = std::io::Write::flush(&mut cf);
        }
        eprintln!("{body}");
        if journal {
            humanity_core::play_journal::note_panic(&info.to_string()); // written at once
        }
        default_hook(info);
    }));
    // The play journal beside the logs folder (docs/design/play-journal.md): the app's alone.
    if names.play_journal {
        humanity_core::play_journal::start(&dir);
    }
    log::info!("===== HumanityOS v{} starting =====", env!("CARGO_PKG_VERSION"));
    log::info!("log file:  {}", run_path.display());
    log::info!("crash log: {}", crash_path.display());
    log::info!("last run:  {}", dir.join(names.previous).display());
    // Where this start began and where it works, settled before there was a log.
    #[cfg(not(target_os = "android"))]
    crate::start_folder::say();
    log::info!("os: {} arch: {}", std::env::consts::OS, std::env::consts::ARCH);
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
        let mut f = start_log(dir, &APP_LOGS).expect("start the run's log");
        std::io::Write::write_all(&mut f, words.as_bytes()).unwrap();
    }

    /// A start keeps the last run's log as game.prev.log and begins an empty game.log; the start after
    /// replaces it, so there is only ever one previous run, never a pile.
    #[test]
    fn a_start_keeps_the_last_run_and_only_the_last() {
        let dir = humanity_core::test_temp::dir("log_files_rotate");
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e} (the folder holds {:?})", names(&dir)));

        // The first start ever: nothing to keep.
        write_run(&dir, "first run, then a crash\n");
        assert_eq!(names(&dir), [RUN], "a first start made something besides game.log");

        // The start after it: the crashed run is kept, the new log starts empty.
        let f = start_log(&dir, &APP_LOGS).unwrap();
        assert_eq!(read(PREVIOUS), "first run, then a crash\n", "the last run's log was not kept");
        assert_eq!(read(RUN), "", "this run's log did not start empty");
        drop(f);

        // Two more starts: game.prev.log is always the run just before, and nothing stacks up.
        write_run(&dir, "second run\n");
        write_run(&dir, "third run\n");
        assert_eq!(read(PREVIOUS), "second run\n");
        assert_eq!(read(RUN), "third run\n");
        assert_eq!(names(&dir), [RUN, PREVIOUS], "old logs piled up");
    }
}
