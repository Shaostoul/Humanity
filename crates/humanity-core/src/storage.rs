//! Storage-mode resolution (v0.707): WHERE HumanityOS keeps a user's files.
//!
//! Operator design (2026-07-06, after his dad's exe littered a Downloads
//! folder and the v0.706 APPDATA fix raised the external-drive question):
//! the user chooses on first boot, and every existing setup keeps working
//! untouched. Four states:
//!
//! - **Portable** — a `portable.txt` marker sits beside the exe. EVERYTHING
//!   (data, saves, config incl. the encrypted identity, logs) lives beside
//!   the exe, so a USB/external-drive install travels between machines as
//!   one folder. Chosen explicitly on first boot (or by hand-creating the
//!   marker).
//! - **LegacyBesideExe** — a `data/` dir sits beside the exe but there is no
//!   marker (pre-v0.706 installs, and the operator's dad). Behaves EXACTLY
//!   like before this feature: game data reads beside the exe, while saves/
//!   config/logs stay in the OS dir where such installs already have them.
//!   Nothing strands, nothing moves.
//! - **Installed** — the OS per-user dir (%APPDATA%\HumanityOS on Windows,
//!   XDG / Application Support elsewhere) holds real content. Writable state
//!   lives there; the exe can sit anywhere, move, update, or be deleted
//!   without touching the user's files.
//! - **Undecided** — a truly fresh machine: nothing beside the exe, nothing
//!   in the OS dir. The title screen shows the "where should HumanityOS keep
//!   your files?" chooser BEFORE identity creation, so nothing is written
//!   until the user decides. (GUI-first rule: the choice is an in-app step,
//!   never a CLI flag.)
//!
//! Detection checks for meaningful CONTENT (config.json / data/ / saves/),
//! not the bare OS root dir — `AppConfig::config_path()` historically
//! `create_dir_all`s the root as a side effect, and an empty root must not
//! flip a fresh machine to Installed.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;

/// Keeping the data folder current after an update (BUG-163 part 2): the stamp of what the game
/// wrote, the refresh on start, and Settings > Data's view of it.
pub mod refresh;

/// The resolved data directory, set once at startup (from `find_data_dir`, lib.rs) so cached
/// loaders (laws, glossary, garden, homes) read the SAME CWD-independent path the main
/// app uses, instead of a bare relative "data" that only resolves when the process CWD
/// happens to contain data/. Falls back to "data" if never set (tests/snapshots). In the core
/// since the crate split's backlog (2026-10-31): about 50 files below the engine read it.
pub static DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// The resolved data dir (or "data" if not yet set).
///
/// In a test build, "data" when the working directory holds one, else the repo's own data/. Cargo
/// starts each test program in its own package's folder, and since the crate split's rung 2
/// (2026-11-02) the simulation's tests live in crates/humanity-systems/ and the like, where no
/// data/ sits: `cargo test` (`just verify-relay`) ran them on no data at all, and four of them,
/// whose notices are read from data/i18n/en.json in the server build, failed. scripts/lib-tests.js
/// starts every program from the repo root, which hid it. No product build carries this branch.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = DATA_DIR.get() {
        return dir.clone();
    }
    let here = PathBuf::from("data");
    #[cfg(any(test, feature = "test-support"))]
    {
        if !here.is_dir() {
            return Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        }
    }
    here
}

/// The app's `assets` folder (sounds, models, textures, shaders): the one beside the data folder
/// [`data_dir`] resolves, the folder above `data/` holding both, as the downloaded zip and a
/// checkout lay them out (`AssetManager::resolve_model_path` finds models the same way). With the
/// data folder never resolved (a test, "data"), the relative "assets", as before.
///
/// The sound paths were relative ("assets/<path>") and the sound catalogue, the loudness data and
/// Settings > Sound > Sound levels read a relative "data" (BUG-268), so they worked only when the
/// process started in the app's own folder: started from anywhere else (a terminal, a shortcut with
/// no "Start in"), every sound and every level was missing while the music, reading this resolver's
/// folder, played.
pub fn assets_dir() -> PathBuf {
    assets_dir_for(&data_dir())
}

/// The `assets` folder beside `data` (the folder above it): see [`assets_dir`].
pub fn assets_dir_for(data: &Path) -> PathBuf {
    match data.parent() {
        Some(above) => above.join("assets"),
        None => PathBuf::from("assets"),
    }
}

/// The four storage states. See the module docs for what each means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageMode {
    Portable,
    LegacyBesideExe,
    Installed,
    Undecided,
}

/// The portable-mode marker filename, beside the exe.
pub const PORTABLE_MARKER: &str = "portable.txt";

static MODE: RwLock<Option<StorageMode>> = RwLock::new(None);

/// How many first-boot choices this run made ([`choose_installed`], [`choose_portable`]): each can
/// move config.json and the files beside it, so what watches one of them (the key file,
/// config/keybinds_file.rs `follow_storage_choice`) looks at this count once a frame.
static CHOICES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// How many first-boot storage choices this run made ([`CHOICES`]).
pub fn choices_made() -> u64 {
    CHOICES.load(std::sync::atomic::Ordering::Relaxed)
}

/// Directory the running exe lives in (`.` when unresolvable).
pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// THE STAND-IN FOR THE PERSON'S OWN FOLDER IN A TEST BUILD (BUG-443, 2026-12-01): a folder of
/// this test program's own in the system temp folder, `hum_testdata_<pid>` (created; `just
/// clean-test-temp` sweeps old ones), in any build with `cfg(test)` or this crate's `test-support`
/// feature, which every workspace member's test build turns on through its dev-dependencies and no
/// product build does. [`os_root`] and the engine's `AppConfig::config_path` answer it first, so no
/// test can write the person's real settings, identity or any store beside them: on 2026-12-01 lib
/// tests that switched chat servers saved their own settings over the operator's real config.json
/// and emptied his desktop identity.
#[cfg(any(test, feature = "test-support"))]
pub fn test_stand_in_root() -> Option<PathBuf> {
    let root = std::env::temp_dir().join(format!("{}testdata_{}", crate::test_temp::PREFIX, std::process::id()));
    let _ = std::fs::create_dir_all(&root);
    Some(root)
}

/// A product build has no stand-in: always None.
#[cfg(not(any(test, feature = "test-support")))]
pub fn test_stand_in_root() -> Option<PathBuf> {
    None
}

/// HUMANITY_DATA_DIR, when set: the folder that holds the whole data folder in place of the OS
/// one (config.json and identity.json, which `AppConfig::config_path` puts there, and every store
/// under [`os_root`] and the messages' folder). A second profile on one computer, and every dev
/// launcher's sandbox (2026-12-01, after BUG-443: scripts/tests/launcher-sandbox.test.js), so an
/// agent's boot never reads or writes the person's own settings or identity.
pub fn data_dir_override() -> Option<PathBuf> {
    let dir = std::env::var("HUMANITY_DATA_DIR").ok()?;
    let dir = dir.trim();
    (!dir.is_empty()).then(|| PathBuf::from(dir))
}

/// The OS per-user root for HumanityOS (`%APPDATA%\HumanityOS` etc.),
/// WITHOUT any subdir. None when the platform env vars are absent. In a test build, the test
/// program's own stand-in folder ([`test_stand_in_root`]); else HUMANITY_DATA_DIR's folder when it
/// is set ([`data_dir_override`]).
pub fn os_root() -> Option<PathBuf> {
    if let Some(stand_in) = test_stand_in_root() {
        return Some(stand_in);
    }
    if let Some(dir) = data_dir_override() {
        return Some(dir);
    }
    #[cfg(target_os = "windows")]
    {
        return std::env::var("APPDATA")
            .ok()
            .map(|a| PathBuf::from(a).join("HumanityOS"));
    }
    #[cfg(target_os = "macos")]
    {
        return std::env::var("HOME").ok().map(|h| {
            PathBuf::from(h)
                .join("Library")
                .join("Application Support")
                .join("HumanityOS")
        });
    }
    // Android (rung A1, 2026-11-14): the same layout under HOME, which the app's entry point
    // (src/android.rs) points at the app's own private folder before anything runs, so every
    // path below the OS root, the logs' and the config's included, stays inside the app.
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            return Some(PathBuf::from(xdg).join("HumanityOS"));
        }
        return std::env::var("HOME").ok().map(|h| {
            PathBuf::from(h).join(".local").join("share").join("HumanityOS")
        });
    }
    #[allow(unreachable_code)]
    None
}

/// Pure detection given the two roots — unit-tested below.
fn detect(exe_dir: &Path, os_root: Option<&Path>) -> StorageMode {
    if exe_dir.join(PORTABLE_MARKER).exists() {
        return StorageMode::Portable;
    }
    if exe_dir.join("data").is_dir() {
        return StorageMode::LegacyBesideExe;
    }
    if let Some(root) = os_root {
        // Meaningful content only — the bare root dir may exist as a
        // config_path() side effect on a machine that never chose.
        if root.join("config.json").exists()
            || root.join("data").is_dir()
            || root.join("saves").is_dir()
        {
            return StorageMode::Installed;
        }
    }
    StorageMode::Undecided
}

/// The resolved storage mode, detected once and cached. `choose_*` updates it.
pub fn mode() -> StorageMode {
    if let Some(m) = *MODE.read().unwrap() {
        return m;
    }
    // A phone app keeps its files in its own private folder, which Android chooses: there is no
    // folder beside an exe to be portable in (the "exe" is the system's app_process), so the
    // first-boot chooser is never asked and the first run writes the data there at once.
    // A test build is an existing install in its stand-in folder (BUG-443): before the stand-in,
    // every test program on a developer's machine found the person's real config.json and detected
    // Installed, and the tests that draw the first run (the backup card, the stay-connected offer)
    // were written against that; detecting would now answer Undecided or Installed by whether
    // another test had saved into the stand-in yet.
    let m = if crate::platform::device::ANDROID || test_stand_in_root().is_some() {
        StorageMode::Installed
    } else {
        detect(&exe_dir(), os_root().as_deref())
    };
    *MODE.write().unwrap() = Some(m);
    m
}

/// First-boot choice: keep files in the OS per-user dir. Creates the root and
/// extracts the editable data copy there.
pub fn choose_installed() {
    if let Some(root) = os_root() {
        let _ = std::fs::create_dir_all(&root);
    }
    *MODE.write().unwrap() = Some(StorageMode::Installed);
    CHOICES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    extract_data_if_needed();
    log::info!("Storage mode chosen: Installed ({:?})", os_root());
}

/// First-boot choice: portable — everything beside the exe. Writes the marker
/// and extracts the editable data copy there.
pub fn choose_portable() {
    let marker = exe_dir().join(PORTABLE_MARKER);
    let _ = std::fs::write(
        &marker,
        "HumanityOS portable mode.\n\
         This file tells HumanityOS to keep ALL of your files (game data,\n\
         saves, settings, identity, logs) in this folder, next to the app,\n\
         so the whole folder travels between machines (USB drive friendly).\n\
         Delete this file and restart to switch back to per-user storage.\n",
    );
    *MODE.write().unwrap() = Some(StorageMode::Portable);
    CHOICES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    extract_data_if_needed();
    log::info!("Storage mode chosen: Portable ({})", exe_dir().display());
}

/// The folder config.json and identity.json are in, with the person's own files beside them ([`PERSON_FILES`]):
/// `AppConfig::config_path` puts them there, and the small program that starts first reads the language and makes its
/// copy from there without the engine.
pub fn settings_dir() -> PathBuf {
    // HUMANITY_DATA_DIR first (a second profile), then a test build's own stand-in folder, never the person's real
    // settings (BUG-443), then beside a portable exe (v0.707), identity included, so its folder travels as one.
    if let Some(dir) = data_dir_override().or_else(test_stand_in_root) {
        return dir;
    }
    if mode() == StorageMode::Portable {
        return exe_dir();
    }
    per_user_settings_dir()
}

/// [`settings_dir`] when the install is not portable: a place that does not change when the exe moves.
pub fn per_user_settings_dir() -> PathBuf {
    if let Some(dir) = data_dir_override().or_else(test_stand_in_root) {
        return dir;
    }
    let own = if cfg!(target_os = "windows") {
        std::env::var("APPDATA").ok().map(|a| PathBuf::from(a).join("HumanityOS"))
    } else {
        std::env::var("HOME").ok().map(|h| PathBuf::from(h).join(".config").join("HumanityOS"))
    };
    own.unwrap_or_else(exe_dir)
}

/// The folder of the person's saves: beside a portable exe, else in the OS folder ([`os_root`]).
pub fn saves_dir() -> PathBuf {
    portable_saves_dir().or_else(|| os_root().map(|r| r.join("saves"))).unwrap_or_else(|| PathBuf::from("saves"))
}

/// The folder of the person's messages. On Linux and macOS it is `~/.humanityos/dms`, where the first phones put it too:
/// moving it would hide every saved conversation (caught at merge, 2026-12-01).
pub fn messages_dir() -> PathBuf {
    if let Some(root) = test_stand_in_root().or_else(data_dir_override) {
        return root.join("dms");
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("HumanityOS").join("dms")
    } else if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home).join(".humanityos").join("dms")
    } else {
        PathBuf::from("dms")
    }
}

/// Saves dir override for Portable mode (else caller uses the OS dir).
pub fn portable_saves_dir() -> Option<PathBuf> {
    (mode() == StorageMode::Portable).then(|| exe_dir().join("saves"))
}

/// Logs dir override for Portable mode (else caller uses the OS dir).
pub fn portable_logs_dir() -> Option<PathBuf> {
    (mode() == StorageMode::Portable).then(|| exe_dir().join("logs"))
}

/// The writable game-data dir for the current mode (extraction target and
/// editor-save target). None while Undecided (nothing may be written yet)
/// or when the OS root is unresolvable.
pub fn writable_data_dir() -> Option<PathBuf> {
    match mode() {
        StorageMode::Portable | StorageMode::LegacyBesideExe => Some(exe_dir().join("data")),
        StorageMode::Installed => os_root().map(|r| r.join("data")),
        StorageMode::Undecided => None,
    }
}

/// Write the embedded, editable game-data files to the mode's writable data dir on its first
/// run, and keep them current after every update (no-op if Undecided, or if the OS root is
/// unresolvable: reads fall back to the embedded copies either way). This is what enables
/// file-based modding without ever littering a folder the user didn't choose (pre-v0.706 this
/// dumped ~70 files beside the exe).
///
/// The folder exists: `refresh::refresh_on_start` brings every shipped file nobody edited up to
/// this exe's copy and keeps every edited one (BUG-163 part 2, docs/design/data-folder-updates.md;
/// before 2026-10-12 an update replaced only the exe and the folder kept the files of the version
/// that first ran). It never touches a source tree's data/ or a folder reached through a link.
pub fn extract_data_if_needed() {
    let data_dir = match writable_data_dir() {
        Some(d) => d,
        None => return,
    };
    if data_dir.exists() {
        refresh::refresh_on_start(&data_dir);
        return;
    }
    log::info!("First run: extracting editable game data to {:?}", data_dir);
    extract_embedded_to(&data_dir);
    log::info!("Data extraction complete");
}

/// Write every embedded data file under `data_dir`, and the stamp of what was written
/// (`refresh::write_fresh`): what `extract_data_if_needed` does on a first run, once it has
/// decided to, and then say so once. Best-effort per file: a failed write is logged and the rest
/// go on (reads fall back to the embedded copy of anything missing). The home designs come out as
/// the PLAYER'S OWN homes (`embedded_data::get_embedded` gives the own-home text, not the shipped
/// default's, whose header says it is never written by the game).
///
/// The extraction list IS embedded_data::EMBEDDED_KEYS (v0.743) — one
/// canonical enumeration, unit-tested against the get_embedded match, so
/// this can no longer drift the way the old hand list did (it had missed
/// star_systems/sol.json + index.json and still extracted the stale
/// solar_system/bodies.json alias). Runtime files with NO embedded copy
/// (food/crop_nutrition.ron, world/showcase.ron, ...) are the tracked
/// distributed-build-completeness follow-up.
pub fn extract_embedded_to(data_dir: &Path) {
    let shipped: Vec<(&str, &[u8])> = crate::embedded_data::EMBEDDED_KEYS
        .iter()
        .filter_map(|rel| crate::embedded_data::get_embedded(rel).map(|text| (*rel, text.as_bytes())))
        .collect();
    let (_, failed) = refresh::write_fresh(data_dir, refresh::VERSION, &shipped);
    for f in &failed {
        log::warn!("Failed to extract {}: {}", f.file, f.why);
    }
    // This run (and every later one, until the files are edited) runs on the
    // copies compiled into this exe, written out: say so once (BUG-133). A rig
    // never gets here: its data dir always exists (a junction to the tree's).
    crate::embedded_data::note_builtin_copy(
        "*",
        format_args!("first run: every data file was written out to {} from the copies compiled into this exe", data_dir.display()),
    );
}

// ── Storage-mode MIGRATION (v0.742, the "move my files" Settings tool) ──
//
// Safety contract (this moves the encrypted identity, so it is copy-first,
// commit-last, delete-never):
//   1. Every file is COPIED before anything about the mode changes. A failed
//      copy aborts with the install untouched.
//   2. The mode "commit" (writing / removing portable.txt) happens LAST.
//   3. Source files are NEVER deleted. Portable -> per-user renames the
//      exe-side `data` dir to `data-backup[-N]` (rename, not delete) purely so
//      next-boot detection lands on Installed instead of LegacyBesideExe;
//      everything else stays in place as an inert backup.
//   4. A database is copied by SQLite's own online backup, never byte by byte
//      ([`copy_database`]): the desktop's own relay may be writing to it (BUG-488).
//   5. The copying runs on a worker thread, reporting to a [`SwitchProgress`]
//      that Settings > Data reads (BUG-489); nothing here waits on the screen.

/// How far a storage switch's copying has got (BUG-489, 2026-12-09). The switch copies on a worker
/// thread (the AI models alone can be gigabytes), and Settings > Data reads this each frame for its
/// progress line. Atomics, so the page reads while the worker writes, with no lock between them.
#[derive(Debug, Default)]
pub struct SwitchProgress {
    /// The bytes of every file this switch copies, counted before the first copy.
    pub total_bytes: AtomicU64,
    /// The bytes copied so far.
    pub copied_bytes: AtomicU64,
    /// The files copied so far.
    pub copied_files: AtomicU64,
}

/// Bytes under `path` (a file's size, a folder's files added up; nothing there is 0).
fn tree_bytes(path: &Path) -> u64 {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_file() => m.len(),
        Ok(m) if m.is_dir() => std::fs::read_dir(path)
            .map(|rd| rd.flatten().map(|e| tree_bytes(&e.path())).sum())
            .unwrap_or(0),
        _ => 0,
    }
}

/// The first 16 bytes of every SQLite database (https://www.sqlite.org/fileformat2.html, "The
/// Database Header"): how a copy knows a database whatever its file is called.
const SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";

/// Is `path` an SQLite database?
fn is_sqlite(path: &Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 16];
    std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_ok() && &head == SQLITE_HEADER
}

/// The files SQLite keeps beside a database while it is open (its write-ahead log, the log's index,
/// a rollback journal), by the suffix on the database's own name.
const SQLITE_SIDE_FILES: &[&str] = &["-wal", "-shm", "-journal"];

/// Is `name` in `dir` one of those side files of a database beside it? The database's copy
/// ([`copy_database`]) sees to them. Copied as files from a database in use they are read mid-write, and
/// beside the copy SQLite would replay a log from another moment onto it.
fn is_sqlite_side_file(dir: &Path, name: &str) -> bool {
    SQLITE_SIDE_FILES
        .iter()
        .any(|side| name.strip_suffix(side).is_some_and(|db| !db.is_empty() && is_sqlite(&dir.join(db))))
}

/// Copy one file, counting it in `progress`. A database goes through SQLite's own online backup
/// ([`copy_database`]); anything else is copied a megabyte at a time, so the progress line moves
/// through a model file of several gigabytes instead of standing still on it.
fn copy_file(src: &Path, dst: &Path, progress: &SwitchProgress) -> std::io::Result<()> {
    if is_sqlite(src) {
        copy_database(src, dst).map_err(std::io::Error::other)?;
        progress.copied_bytes.fetch_add(tree_bytes(src), Ordering::Relaxed);
    } else {
        use std::io::{Read, Write};
        let mut from = std::fs::File::open(src)?;
        let mut to = std::fs::File::create(dst)?;
        let mut buf = vec![0u8; 1 << 20];
        loop {
            let n = from.read(&mut buf)?;
            if n == 0 {
                break;
            }
            to.write_all(&buf[..n])?;
            progress.copied_bytes.fetch_add(n as u64, Ordering::Relaxed);
        }
        to.flush()?;
        // What std::fs::copy keeps too: a downloaded program that could run still can (Linux, macOS).
        std::fs::set_permissions(dst, from.metadata()?.permissions())?;
    }
    progress.copied_files.fetch_add(1, Ordering::Relaxed);
    Ok(())
}

/// COPY A DATABASE THAT MAY BE IN USE (BUG-488, 2026-12-09). The desktop's own relay keeps
/// `relay/relay.db` open and writing the whole time it runs, in SQLite's write-ahead mode. A
/// file-by-file copy of a database being written fails on Windows (SQLite locks part of the log's
/// index: "another process has locked a portion of the file", so the switch could not run at all)
/// and elsewhere reads the file while SQLite folds its log back into it, a copy SQLite reports as
/// damaged. SQLite's online backup (https://www.sqlite.org/backup.html) reads the database as one
/// moment, its log included, while the relay goes on writing. All the pages in ONE step: smaller
/// steps start over each time another connection writes, which a busy relay does all the time.
/// The source is opened read-only (never changed); the copy, once closed, has no side files. A copy
/// refused as busy is tried again for ten seconds, then the switch stops and says so.
#[cfg(feature = "native")]
fn copy_database(src: &Path, dst: &Path) -> Result<(), String> {
    use rusqlite::backup::{Backup, StepResult};
    use rusqlite::{Connection, OpenFlags};
    let name = src.display();
    for side in std::iter::once("").chain(SQLITE_SIDE_FILES.iter().copied()) {
        let _ = std::fs::remove_file(format!("{}{side}", dst.display()));
    }
    let from = Connection::open_with_flags(src, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)
        .map_err(|e| format!("{name}: {e}"))?;
    from.busy_timeout(std::time::Duration::from_secs(10)).map_err(|e| format!("{name}: {e}"))?;
    let mut to = Connection::open(dst).map_err(|e| format!("{}: {e}", dst.display()))?;
    let backup = Backup::new(&from, &mut to).map_err(|e| format!("{name}: {e}"))?;
    for _ in 0..100 {
        match backup.step(-1).map_err(|e| format!("{name}: {e}"))? {
            StepResult::Done => return Ok(()),
            StepResult::More => continue,
            _busy_or_locked => std::thread::sleep(std::time::Duration::from_millis(100)),
        }
    }
    Err(format!("{name}: the database stayed busy for ten seconds; try the switch again"))
}

/// Without SQLite in this crate: for the small program that starts first (crates/humanity-first), which copies the
/// person's files only once every program that could write them has ended. A database nobody has open is its file and
/// the side files a crash left, which hold what was written last, so all of them are copied and SQLite puts them
/// together when the copy is opened. (The server is built this way too, and never copies one.)
#[cfg(not(feature = "native"))]
fn copy_database(src: &Path, dst: &Path) -> Result<(), String> {
    for side in std::iter::once("").chain(SQLITE_SIDE_FILES.iter().copied()) {
        let (from, to) = (format!("{}{side}", src.display()), format!("{}{side}", dst.display()));
        if side.is_empty() || Path::new(&from).exists() {
            std::fs::copy(&from, to).map_err(|e| format!("{from}: {e}"))?;
        }
    }
    Ok(())
}

/// Recursively copy a directory tree (regular files only), counting each in `progress`
/// ([`copy_file`]: a database by SQLite's backup, its side files left out). Returns the number of
/// files copied. A missing source is Ok(0) — "nothing to move" is a valid migration state, not an
/// error.
fn copy_tree(src: &Path, dst: &Path, progress: &SwitchProgress) -> std::io::Result<u32> {
    if !src.exists() {
        return Ok(0);
    }
    let mut copied = 0u32;
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let name = entry.file_name().to_string_lossy().to_string();
        let to = dst.join(&name);
        if ty.is_dir() {
            copied += copy_tree(&entry.path(), &to, progress)?;
        } else if ty.is_file() {
            if is_sqlite_side_file(src, &name) {
                // Counted as done: the database's copy holds it.
                progress.copied_bytes.fetch_add(tree_bytes(&entry.path()), Ordering::Relaxed);
                continue;
            }
            copy_file(&entry.path(), &to, progress)?;
            copied += 1;
        }
    }
    Ok(copied)
}

/// First free `<base>-backup[-N]` name beside `base` (never overwrites).
fn unique_backup_name(base: &Path) -> PathBuf {
    let first = base.with_file_name(format!(
        "{}-backup",
        base.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
    ));
    if !first.exists() {
        return first;
    }
    for n in 1.. {
        let candidate = base.with_file_name(format!(
            "{}-backup-{n}",
            base.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
        ));
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!()
}

/// The per-user subtrees a migration carries between the OS folder and the exe's (the files
/// beside config.json are [`carry_person_files`]'s). `ai` (the models a person chose to download,
/// src/ai/paths.rs) follows the mode the same way, and so does `program` (the versions of HumanityOS's big part,
/// crates/humanity-first): without it a moved install would start the version its exe was downloaded with.
const MIGRATE_DIRS: &[&str] = &["data", "saves", "logs", "backups", "cache", "ai", "program"];

/// THE PERSON'S OWN FILES BESIDE CONFIG.JSON, which a storage switch carries to the new settings
/// folder ([`carry_person_files`]; BUG-480, 2026-12-09). Each is written by a store that finds its
/// file from `AppConfig::config_path()`, so it follows the mode: the identity (identity.json,
/// config/identity_file.rs, since BUG-445), the copy a settings save kept of an identity
/// (config/identity_kept.rs), the key file (config/keybinds_file.rs), the protected setup, Files'
/// "from here" list and the file picker's memory. A switch that left identity.json behind started
/// with NO identity. The engine's src/config/person_files_tests.rs holds this list to those stores'
/// own paths.
pub const PERSON_FILES: &[&str] = &[
    "config.json",
    "identity.json",
    "config.identity-kept.json",
    "keybinds.toml",
    "protected_setup.json",
    "media_from_here.json",
    "file_picker.json",
    "crash-report.json",
];

/// Numbered kept copies beside config.json, by the start of their names: an identity an action
/// replaced (`identity.kept-<n>.json`) and a key file the Controls page wrote over while it did not
/// read (`keybinds.kept-<n>.toml`, BUG-479).
pub const PERSON_FILE_PREFIXES: &[&str] = &["identity.kept-", "keybinds.kept-"];

/// Folders beside config.json that are the person's own: the private profile, organisations,
/// tasks, the desktop's own relay (its database and keys), music (favourites, own scores), your
/// stuff, your earnings, my own calendar events, your notes, the synced folders' state and kept copies, and your
/// server's books before you publish them.
pub const PERSON_DIRS: &[&str] = &["profile", "orgs", "tasks", "relay", "music", "stuff", "earnings", "calendar", "notes", "synced", "books"];

/// Is `name` beside config.json one of the person's own files or folders?
fn is_person_entry(name: &str, is_dir: bool) -> bool {
    if is_dir {
        PERSON_DIRS.contains(&name)
    } else {
        PERSON_FILES.contains(&name) || PERSON_FILE_PREFIXES.iter().any(|p| name.starts_with(p))
    }
}

/// Copy every one of the person's own files and folders in `from` (the folder config.json is in
/// now) to `to` (where it will be): [`PERSON_FILES`], [`PERSON_FILE_PREFIXES`] and
/// [`PERSON_DIRS`], and nothing else in that folder (beside a portable exe sit the app's own files
/// and whatever else the person keeps there). Never writes over: a file already at the destination
/// is renamed to `<name>-backup[-N]` first (as [`copy_identity`] always did for config.json), and
/// so is a folder. The same folder on both sides (HUMANITY_DATA_DIR) carries nothing.
fn carry_person_files(from: &Path, to: &Path, progress: &SwitchProgress) -> Result<u32, String> {
    if !carries_between(from, to) {
        return Ok(0);
    }
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let mut copied = 0u32;
    for entry in person_entries(from)? {
        let name = entry.file_name().to_string_lossy().to_string();
        let dst = to.join(&name);
        if entry.path().is_dir() {
            if dst.exists() {
                let backup = unique_backup_name(&dst);
                std::fs::rename(&dst, &backup).map_err(|e| format!("could not back up the existing {}: {e}", dst.display()))?;
            }
            copied += copy_tree(&entry.path(), &dst, progress).map_err(|e| format!("{name}: {e}"))?;
        } else {
            copied += copy_identity(&entry.path(), &dst, progress)?;
        }
    }
    Ok(copied)
}

/// Keep a copy of the person's own things in the folder `to`, which is new: their files beside config.json in
/// `settings` ([`PERSON_FILES`], [`PERSON_FILE_PREFIXES`], [`PERSON_DIRS`]) and each of `folders`, under the name
/// given with it (their saves, their messages). For going back to an older version (crates/humanity-first,
/// way_back.rs), which may not read all a newer one wrote. How many files were copied; an error
/// leaves what was copied so far, and the person's own as they were.
pub fn keep_person_files(settings: &Path, folders: &[(&str, PathBuf)], to: &Path) -> Result<u32, String> {
    let progress = SwitchProgress::default();
    let mut copied = carry_person_files(settings, to, &progress)?;
    for (name, folder) in folders {
        copied += copy_tree(folder, &to.join(name), &progress).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    Ok(copied)
}

/// Does a carry from `from` to `to` copy anything? Not when they are the same folder
/// (HUMANITY_DATA_DIR), nor from a folder that is not there.
fn carries_between(from: &Path, to: &Path) -> bool {
    let same = match (from.canonicalize(), to.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => from == to,
    };
    !same && from.is_dir()
}

/// The person's own files and folders in `from` ([`is_person_entry`]), by name.
fn person_entries(from: &Path) -> Result<Vec<std::fs::DirEntry>, String> {
    let mut entries: Vec<std::fs::DirEntry> = std::fs::read_dir(from)
        .map_err(|e| format!("{}: {e}", from.display()))?
        .collect::<Result<_, _>>()
        .map_err(|e| format!("{}: {e}", from.display()))?;
    entries.retain(|e| {
        let name = e.file_name().to_string_lossy().to_string();
        e.file_type().is_ok_and(|ty| (ty.is_file() || ty.is_dir()) && is_person_entry(&name, ty.is_dir()))
    });
    entries.sort_by_key(|e| e.file_name());
    Ok(entries)
}

/// ONE SWITCH'S COPYING, either way round: the person's files beside config.json from `config_from`
/// to `config_to` ([`carry_person_files`]), then each `(from, to)` folder of `trees`. The bytes are
/// counted first, so the progress line can say "of how much".
fn copy_for_switch(config_from: &Path, config_to: &Path, trees: &[(PathBuf, PathBuf)], progress: &SwitchProgress) -> Result<u32, String> {
    let person: u64 = if carries_between(config_from, config_to) {
        person_entries(config_from)?.iter().map(|e| tree_bytes(&e.path())).sum()
    } else {
        0
    };
    let total = person + trees.iter().map(|(from, _)| tree_bytes(from)).sum::<u64>();
    progress.total_bytes.store(total, Ordering::Relaxed);
    let mut copied = carry_person_files(config_from, config_to, progress)?;
    for (from, to) in trees {
        copied += copy_tree(from, to, progress).map_err(|e| e.to_string())?;
    }
    Ok(copied)
}

/// Copy one of the person's files (config.json, identity.json: the ENCRYPTED IDENTITY, and every
/// other [`PERSON_FILES`] entry) preserving any existing destination copy as
/// `<name>-backup[-N]` first — an identity file is never overwritten, period, even though the
/// source is always the live copy (adversarial-review hardening, 2026-07-07).
fn copy_identity(src: &Path, dst: &Path, progress: &SwitchProgress) -> Result<u32, String> {
    if !src.is_file() {
        return Ok(0);
    }
    if dst.is_file() {
        let backup = unique_backup_name(dst);
        std::fs::rename(dst, &backup)
            .map_err(|e| format!("could not back up the existing {}: {e}", dst.display()))?;
    }
    copy_file(src, dst, progress).map_err(|e| e.to_string())?;
    Ok(1)
}

/// Switch a per-user (or legacy) install to PORTABLE: copy the install beside
/// the exe, then write the marker LAST. Originals stay in place as a backup.
/// Err = nothing was committed (the marker is only written on full success).
/// `config_dir`: the folder config.json is in now (`AppConfig::config_path()`'s), whose files of
/// the person's go beside the exe ([`carry_person_files`]). Ok = how many files were copied, for the
/// page's words. It copies for as long as the files take: a worker thread's call, never the drawing
/// thread's, with `progress` read meanwhile (BUG-489).
pub fn migrate_to_portable(config_dir: &Path, progress: &SwitchProgress) -> Result<u32, String> {
    let exe = exe_dir();
    let trees: Vec<(PathBuf, PathBuf)> = match mode() {
        StorageMode::Portable => return Err("Already in portable mode.".into()),
        StorageMode::Undecided => {
            return Err("Choose a storage location first (first-boot chooser).".into())
        }
        StorageMode::Installed => {
            let root = os_root().ok_or("No per-user folder resolvable on this system.")?;
            MIGRATE_DIRS.iter().map(|d| (root.join(d), exe.join(d))).collect()
        }
        // Live game data already sits beside the exe — copy only the
        // per-user pieces (identity/saves/logs), and NOT the per-user
        // `data` dir, which would clobber live modded files with stale ones.
        StorageMode::LegacyBesideExe => match os_root() {
            Some(root) => MIGRATE_DIRS.iter().filter(|d| **d != "data").map(|d| (root.join(d), exe.join(d))).collect(),
            None => Vec::new(),
        },
    };
    let copied = copy_for_switch(config_dir, &exe, &trees, progress)?;
    // Commit LAST: the marker only appears once every copy above succeeded.
    std::fs::write(
        exe.join(PORTABLE_MARKER),
        "HumanityOS portable mode.\n\
         This file tells HumanityOS to keep ALL of your files (game data,\n\
         saves, settings, identity, logs) in this folder, next to the app,\n\
         so the whole folder travels between machines (USB drive friendly).\n\
         Delete this file and restart to switch back to per-user storage.\n",
    )
    .map_err(|e| format!("Copies succeeded but writing the portable marker failed: {e}"))?;
    *MODE.write().unwrap() = Some(StorageMode::Portable);
    log::info!("Storage migrated to Portable ({copied} files copied)");
    Ok(copied)
}

/// Switch a PORTABLE install back to per-user: copy everything into the OS
/// per-user folder, rename the exe-side `data` dir to a backup name (so
/// next-boot detection lands on Installed, not LegacyBesideExe), then remove
/// the marker LAST. Nothing is deleted. `per_user_config_dir`: where config.json goes once the
/// marker is gone (`AppConfig::per_user_config_path()`'s folder: `%APPDATA%\HumanityOS` on
/// Windows, `~/.config/HumanityOS` elsewhere), which every file of the person's beside the exe's
/// config.json goes to ([`carry_person_files`]). Ok = how many files were copied; like
/// [`migrate_to_portable`], a worker thread's call, reporting to `progress` (BUG-489).
pub fn migrate_to_per_user(per_user_config_dir: &Path, progress: &SwitchProgress) -> Result<u32, String> {
    if mode() != StorageMode::Portable {
        return Err("Not in portable mode.".into());
    }
    let exe = exe_dir();
    let root = os_root().ok_or("No per-user folder resolvable on this system.")?;
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let trees: Vec<(PathBuf, PathBuf)> = MIGRATE_DIRS.iter().map(|d| (exe.join(d), root.join(d))).collect();
    let copied = copy_for_switch(&exe, per_user_config_dir, &trees, progress)?;
    // Rename the exe-side data dir out of detection's way (rename, NOT delete).
    let exe_data = exe.join("data");
    let mut data_backup: Option<PathBuf> = None;
    if exe_data.is_dir() {
        let backup = unique_backup_name(&exe_data);
        std::fs::rename(&exe_data, &backup).map_err(|e| e.to_string())?;
        data_backup = Some(backup);
    }
    // Commit LAST: remove the marker; on failure, undo the rename so the
    // install stays fully portable rather than half-switched.
    if let Err(e) = std::fs::remove_file(exe.join(PORTABLE_MARKER)) {
        if let Some(backup) = data_backup {
            let _ = std::fs::rename(&backup, &exe_data);
        }
        return Err(format!("Copies succeeded but removing the portable marker failed: {e}"));
    }
    *MODE.write().unwrap() = Some(StorageMode::Installed);
    log::info!("Storage migrated to per-user ({copied} files copied)");
    Ok(copied)
}

/// The helper other crates' tests share with these (the ship's): behind the `test-support`
/// feature, since a crate's #[cfg(test)] items never reach another crate's tests (the crate split,
/// rung 1).
#[cfg(any(test, feature = "test-support"))]
pub mod fixtures {
    /// A folder of its own for a storage test, deleted when the guard drops.
    pub fn tmp(name: &str) -> crate::test_temp::TempPath {
        crate::test_temp::dir(&format!("storage_test_{name}"))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use super::fixtures::tmp;

    #[test]
    fn copy_tree_copies_nested_files_and_counts_them() {
        let src = tmp("ct_src");
        let dst = tmp("ct_dst");
        std::fs::create_dir_all(src.join("a/b")).unwrap();
        std::fs::write(src.join("top.txt"), "1").unwrap();
        std::fs::write(src.join("a/mid.txt"), "22").unwrap();
        std::fs::write(src.join("a/b/deep.txt"), "333").unwrap();
        let progress = SwitchProgress::default();
        let n = copy_tree(&src, &dst, &progress).unwrap();
        assert_eq!(n, 3);
        assert_eq!(std::fs::read_to_string(dst.join("a/b/deep.txt")).unwrap(), "333");
        // Each file counted in the progress line's numbers (BUG-489), bytes and files.
        assert_eq!(progress.copied_bytes.load(Ordering::Relaxed), 6);
        assert_eq!(progress.copied_files.load(Ordering::Relaxed), 3);
        assert_eq!(tree_bytes(&src), 6, "what the switch counts as its total before it copies");
        // Source untouched (copy, not move).
        assert!(src.join("top.txt").exists());
        // Missing source is Ok(0), not an error.
        assert_eq!(copy_tree(&src.join("nope"), &dst, &progress).unwrap(), 0);
    }

    #[test]
    fn copy_identity_backs_up_the_destination_before_overwriting() {
        let d = tmp("ci");
        let src = d.join("src_config.json");
        let dst = d.join("config.json");
        std::fs::write(&src, "live-identity").unwrap();
        std::fs::write(&dst, "old-identity").unwrap();
        assert_eq!(copy_identity(&src, &dst, &SwitchProgress::default()).unwrap(), 1);
        assert_eq!(std::fs::read_to_string(&dst).unwrap(), "live-identity");
        // The pre-existing destination copy survives under a backup name.
        let backup = d.join("config.json-backup");
        assert_eq!(std::fs::read_to_string(&backup).unwrap(), "old-identity");
        // Missing source = Ok(0), destination untouched.
        assert_eq!(copy_identity(&d.join("nope.json"), &dst, &SwitchProgress::default()).unwrap(), 0);
        assert_eq!(std::fs::read_to_string(&dst).unwrap(), "live-identity");
    }

    #[test]
    fn unique_backup_name_never_collides() {
        let d = tmp("ubn");
        let base = d.join("data");
        std::fs::create_dir_all(&base).unwrap();
        let first = unique_backup_name(&base);
        assert!(first.ends_with("data-backup"));
        std::fs::create_dir_all(&first).unwrap();
        let second = unique_backup_name(&base);
        assert!(second.ends_with("data-backup-1"));
        std::fs::create_dir_all(&second).unwrap();
        assert!(unique_backup_name(&base).ends_with("data-backup-2"));
    }

    #[test]
    fn fresh_machine_is_undecided() {
        let exe = tmp("fresh_exe");
        let os = tmp("fresh_os"); // exists but EMPTY (config_path side effect)
        assert_eq!(detect(&exe, Some(&os)), StorageMode::Undecided);
        assert_eq!(detect(&exe, None), StorageMode::Undecided);
    }

    #[test]
    fn marker_beside_exe_is_portable_and_beats_everything() {
        let exe = tmp("marker_exe");
        std::fs::write(exe.join(PORTABLE_MARKER), "x").unwrap();
        // Even with legacy data beside the exe AND installed content, the
        // explicit marker wins.
        std::fs::create_dir_all(exe.join("data")).unwrap();
        let os = tmp("marker_os");
        std::fs::write(os.join("config.json"), "{}").unwrap();
        assert_eq!(detect(&exe, Some(&os)), StorageMode::Portable);
    }

    #[test]
    fn data_beside_exe_without_marker_is_legacy() {
        let exe = tmp("legacy_exe");
        std::fs::create_dir_all(exe.join("data")).unwrap();
        // Legacy wins over Installed content (the dad case: beside-exe data
        // from a pre-v0.706 extraction + APPDATA config from normal use).
        let os = tmp("legacy_os");
        std::fs::write(os.join("config.json"), "{}").unwrap();
        assert_eq!(detect(&exe, Some(&os)), StorageMode::LegacyBesideExe);
    }

    #[test]
    fn os_root_content_is_installed() {
        let exe = tmp("inst_exe");
        for content in ["config.json", "data", "saves"] {
            let os = tmp(&format!("inst_os_{content}"));
            if content == "config.json" {
                std::fs::write(os.join(content), "{}").unwrap();
            } else {
                std::fs::create_dir_all(os.join(content)).unwrap();
            }
            assert_eq!(detect(&exe, Some(&os)), StorageMode::Installed, "content: {content}");
        }
    }

    /// A STORAGE SWITCH CARRIES EVERY FILE OF THE PERSON'S BESIDE CONFIG.JSON (the seam review,
    /// 2026-12-09, BUG-480). Since 2026-12-01 (BUG-445) the identity lives in identity.json beside
    /// config.json, but a switch to or from portable copied only config.json and the data, saves,
    /// logs, backups and cache folders: after the switch the app found no identity.json, laid no
    /// identity in, and the kept copies stayed in the old folder, so the start screen never offered
    /// one back. The key file and every store beside config.json stayed behind too. Scratch folders
    /// only (BUG-443: a test never touches the person's own files).
    ///
    /// Seen red 2026-12-09 against the copy as it was (config.json alone): "assertion `left ==
    /// right` failed: identity.json carried whole / left: \"an-older-identity\" / right:
    /// \"the-identity\"" (the destination's identity.json was all there was).
    #[test]
    fn a_switch_carries_the_identity_and_every_file_of_the_persons_beside_config() {
        let from = tmp("carry_from");
        let to = tmp("carry_to");
        let files = [
            ("config.json", "{\"settings\":1}"),
            ("identity.json", "the-identity"),
            ("identity.kept-1.json", "kept-one"),
            ("identity.kept-2.json", "kept-two"),
            ("config.identity-kept.json", "kept-by-a-settings-save"),
            ("keybinds.toml", "[movement]\njump = [\"J\"]\n"),
            ("keybinds.kept-1.toml", "jump = [\"Spce\"]\n"),
            ("protected_setup.json", "{}"),
            ("media_from_here.json", "[]"),
            ("file_picker.json", "{}"),
            ("crash-report.json", "{}"),
            ("profile/private.json", "p"),
            ("orgs/one.json", "o"),
            ("tasks/today.json", "t"),
            ("relay/relay.db", "db"),
            ("music/favourites.json", "m"),
            ("stuff/0a1b2c.stuff", "sealed"),
            ("notes/0a1b2c.notes", "sealed"),
            ("synced/0a1b2c.state", "y"),
        ];
        for (name, text) in files {
            let p = from.join(name);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        // The app's own files beside a portable exe, and anything else in that folder: never carried.
        for other in ["HumanityOS.exe", "README.txt", "assets/sounds/big.ogg", "holiday.jpg"] {
            let p = from.join(other);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "not the person's settings").unwrap();
        }
        // The destination already holds an identity: kept under a backup name, never written over.
        std::fs::write(to.join("identity.json"), "an-older-identity").unwrap();
        std::fs::create_dir_all(to.join("profile")).unwrap();
        std::fs::write(to.join("profile/private.json"), "an-older-profile").unwrap();

        carry_person_files(&from, &to, &SwitchProgress::default()).unwrap();

        for (name, text) in files {
            let got = std::fs::read_to_string(to.join(name)).unwrap_or_else(|e| panic!("{name} was not carried: {e}"));
            assert_eq!(got, text, "{name} carried whole");
            assert!(from.join(name).exists(), "{name} stays where it was (copy, never move)");
        }
        for other in ["HumanityOS.exe", "README.txt", "assets", "holiday.jpg"] {
            assert!(!to.join(other).exists(), "{other} is not the person's settings and was carried");
        }
        assert_eq!(std::fs::read_to_string(to.join("identity.json-backup")).unwrap(), "an-older-identity", "the older identity is kept");
        assert_eq!(std::fs::read_to_string(to.join("profile-backup/private.json")).unwrap(), "an-older-profile", "the older folder is kept whole");
    }

    /// Going back to the version before copies the person's things after a crash, in the small program, which has no
    /// SQLite: what a database held last is still in the file beside it, and that comes along.
    #[cfg(not(feature = "native"))]
    #[test]
    fn a_database_a_crash_left_is_copied_with_what_was_written_last() {
        let (from, to) = (tmp("crashed_db_from"), tmp("crashed_db_to"));
        let saves = from.join("saves");
        std::fs::create_dir_all(&saves).unwrap();
        let files: [(&str, &[u8]); 3] = [("a.db", b"SQLite format 3\0pages"), ("a.db-wal", b"written last"), ("home.ron", b"a save")];
        files.iter().for_each(|(name, bytes)| std::fs::write(saves.join(name), bytes).unwrap());
        let copied = keep_person_files(&from.join("no settings"), &[("saves", saves)], &to.join("copy"));
        assert!(copied.is_ok(), "{copied:?}");
        for (name, bytes) in files {
            assert_eq!(std::fs::read(to.join("copy").join("saves").join(name)).ok().as_deref(), Some(bytes), "{name}");
        }
    }

    /// A DATABASE BEING WRITTEN WHILE THE SWITCH COPIES IT (BUG-488, 2026-12-09): the desktop's own
    /// relay keeps `relay/relay.db` open and writing, in SQLite's write-ahead mode, the whole time it
    /// runs. A writer here does what a busy relay does (rows changed all over the file, its log folded
    /// back into the file after every change) while the switch carries the folder, again and again;
    /// every copy must open and pass SQLite's own `PRAGMA integrity_check` with every row there.
    ///
    /// Seen red first against the plain file-by-file copy (`std::fs::copy` of relay.db, its -shm and
    /// its -wal). On Windows SQLite locks part of the log's index while it is open, so the copy, and
    /// with it the whole switch, failed:
    ///   copy 0: the switch stopped: relay: The process cannot access the file because another
    ///   process has locked a portion of the file. (os error 33)
    /// (Linux and macOS locks are only advisory, so there a plain copy goes ahead and reads the file
    /// mid-write; the integrity check below is what would catch that. Not seen on this machine.)
    #[cfg(feature = "native")]
    #[test]
    fn a_database_written_during_the_switch_is_copied_whole() {
        use rusqlite::Connection;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        const ROWS: i64 = 20_000;
        let from = tmp("live_db_from");
        let db = from.join("relay").join("relay.db");
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        {
            let c = Connection::open(&db).unwrap();
            c.pragma_update(None, "journal_mode", "WAL").unwrap();
            // An index beside the table, so a copy holding one moment of the table and another of the
            // index is one integrity_check sees (the two trees' pages interleave as they grow).
            c.execute_batch("CREATE TABLE t(id INTEGER PRIMARY KEY, k INTEGER, pad BLOB); CREATE INDEX t_k ON t(k);").unwrap();
            let tx = c.unchecked_transaction().unwrap();
            for id in 0..ROWS {
                tx.execute("INSERT INTO t(id, k, pad) VALUES (?1, ?2, zeroblob(1000))", (id, id * 7)).unwrap();
            }
            tx.commit().unwrap();
        }
        let stop = Arc::new(AtomicBool::new(false));
        let writer = {
            let (db, stop) = (db.clone(), stop.clone());
            std::thread::spawn(move || {
                let c = Connection::open(&db).unwrap();
                c.pragma_update(None, "synchronous", "OFF").unwrap();
                let mut n = 0i64;
                while !stop.load(Ordering::Relaxed) {
                    n += 1;
                    // Rows all over the file, their index entries with them; a delete and an insert so
                    // pages split and merge too. The row count stays ROWS.
                    c.execute_batch(&format!(
                        "BEGIN; UPDATE t SET k = abs(random()) % 1000000 WHERE id % 61 = {m};
                         DELETE FROM t WHERE id = {d}; INSERT INTO t(id, k, pad) VALUES ({d}, {n}, zeroblob(1500)); COMMIT;",
                        m = n % 61,
                        d = (n * 7919) % ROWS,
                    ))
                    .unwrap();
                    // Fold the log back into the file, the step that rewrites pages a plain copy is reading.
                    let _ = c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()));
                }
            })
        };
        let whole = |to: &Path, what: &str| {
            for side in ["-wal", "-shm"] {
                assert!(!to.join(format!("relay/relay.db{side}")).exists(), "{what}: the source's relay.db{side} was copied beside the copy");
            }
            let copy = Connection::open(to.join("relay/relay.db")).unwrap();
            let check: String = copy.query_row("PRAGMA integrity_check", [], |r| r.get(0)).unwrap_or_else(|e| e.to_string());
            assert_eq!(check, "ok", "{what} is whole");
            let rows: i64 = copy.query_row("SELECT count(*) FROM t", [], |r| r.get(0)).unwrap();
            assert_eq!(rows, ROWS, "{what} holds every row");
        };
        // Let the writer get going before the first copy.
        std::thread::sleep(std::time::Duration::from_millis(100));
        for attempt in 0..8 {
            let to = tmp(&format!("live_db_to_{attempt}"));
            let carried = carry_person_files(&from, &to, &SwitchProgress::default());
            if let Err(e) = carried {
                stop.store(true, Ordering::Relaxed);
                panic!("copy {attempt}: the switch stopped: {e}");
            }
            let result = std::panic::catch_unwind(|| whole(&to, &format!("copy {attempt} of a database being written")));
            if let Err(p) = result {
                stop.store(true, Ordering::Relaxed);
                let _ = writer.join();
                std::panic::resume_unwind(p);
            }
        }
        stop.store(true, Ordering::Relaxed);
        writer.join().unwrap();
        // The writer gone (its last connection closed folds and removes the -wal and -shm): a database
        // nobody has open copies whole too.
        let to = tmp("live_db_to_closed");
        carry_person_files(&from, &to, &SwitchProgress::default()).unwrap();
        whole(&to, "the copy of a database nobody has open");
    }
}
