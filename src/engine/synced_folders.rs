//! Synced folders: the desktop's half that touches the folders on disk and the sockets
//! (docs/design/synced-folders.md, rung 1, 2026-12-10). The records, the merge, the notes and the
//! state file are net/synced_folders.rs; the Settings rows are gui/pages/settings/synced_folders.rs.
//!
//! - [`ensure`]: the synced folders of the identity unlocked now are loaded (again when another
//!   identity is unlocked). Nothing is loaded while none is: the state is encrypted with a key from
//!   the seed.
//! - [`pump`], every frame from engine/frame_ws_poll.rs: takes in a finished reading of the folders,
//!   starts the next one every `scan_seconds` on a worker thread (never on the drawing thread: every
//!   file is read and hashed), and sends what waits, at the server's pace (`gs.pass_pacer`, shared
//!   with friendship passes and organisation notes), once this connection's mailbox has been read and
//!   while a server is connected (no note is sealed for nowhere).
//! - [`screens_dm`]: THE arrival rule, beside the tasks' (engine/dm.rs `ingest_dm`,
//!   engine/bg_connections.rs `bg_screen`): a DM whose text starts with the marker is never stored or
//!   shown as a message. One from me to me is taken in; one from anyone else is dropped unread.
//! - [`on_mailbox_read`], from engine/dm.rs `sweep_friend_passes`: a manifest of every placed folder
//!   goes out on each new connection (at most every ten minutes), which repairs any note lost or
//!   expired.
//!
//! WRITING INTO A FOLDER ([`FolderDisk`]): crash-safely ([`write_safely`], through a temporary name
//! of this feature's own, which a reading never carries), never through a link (a path any part of
//! which is a link is refused, so no note can write outside its folder), by exact letter case (on a
//! disk that ignores case, `Notes.md` never reads, replaces or removes `notes.md`), and a file
//! replaced or removed for my other device's change is first copied to `<data folder>/synced/kept/
//! <folder id>/<ms>/`, kept 30 days: when that copy cannot be made the file is not touched. The merge
//! never loses a version by design; the kept copies are there in case the design is wrong.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use crate::gui::GuiState;
use crate::net::dm_pq::DmInner;
use crate::net::synced_folders::{self as sf, Disk, Limits, Listed, Synced};

/// The least time between two rounds of manifests for every folder (each new connection starts one).
const ROUND_EVERY: Duration = Duration::from_secs(10 * 60);
/// The least time between two manifests of one folder sent back in answer to another device's.
const ANSWER_EVERY: Duration = Duration::from_secs(5 * 60);
/// A file changed this recently is not judged in this reading (it may still be being written).
const BUSY_MS: u64 = 2_000;
/// How long a copy of a file replaced or removed for another device's change is kept.
const KEPT_FOR: Duration = Duration::from_secs(30 * 24 * 3600);
/// Notes built ahead of sending, at most (the rest of the outbox waits its turn).
const READY_MAX: usize = 8;

/// The folder beside config.json that holds the state files and the kept copies. A test build
/// never names the person's own (tests never touch real data).
pub(crate) fn home() -> PathBuf {
    #[cfg(test)]
    return std::env::temp_dir().join("hum-synced-test-home");
    #[cfg(not(test))]
    crate::config::AppConfig::config_path().with_file_name("synced")
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// One reading of one folder, as the worker sends it back: the folder's id and the place it read,
/// then the files found, or why the folder could not be read, and the files not carried (too big,
/// past the folder's limits).
type ScanResult = (String, PathBuf, Result<Read, String>);

/// What one reading of a folder found: the files (some listed but not judged), the files not
/// carried (past the limits), and the folders and entries inside it that could not be read, whose
/// files are left as they are.
#[derive(Debug, Default)]
struct Read {
    listed: Vec<Listed>,
    not_carried: Vec<String>,
    unreadable: Vec<String>,
}

/// A finished reading, and how many changes from my other devices had been written when it started.
type Reading = (u64, Vec<ScanResult>);

/// A note ready to go, and the versions it finishes (the last note of a batch carries them).
struct Ready {
    text: String,
    done: Vec<(String, String, String)>,
}

/// The synced folders on this device: the state (None until an identity is unlocked) and what this
/// run is doing with it. One field of GuiState.
#[derive(Default)]
pub struct SyncedFolders {
    pub state: Option<Synced>,
    scan: Option<Receiver<Reading>>,
    last_scan: Option<Instant>,
    /// The limits the last reading started with (data/synced_folders.toml, read at each start).
    limits: Limits,
    /// Notes from my other devices taken in this run that changed what is held. A reading started
    /// before one of them saw the folder as it was before that change, and would take the change
    /// for an edit made here back to the old words: such a reading is thrown away (`collect_scan`).
    arrivals: u64,
    ready: VecDeque<Ready>,
    /// (folder, path) whose notes are built and not all sent yet.
    in_flight: HashSet<(String, String)>,
    /// Folders whose manifest goes next.
    manifest_due: HashSet<String>,
    /// When each folder's last manifest went.
    manifest_at: HashMap<String, Instant>,
    /// When the last round of manifests started.
    round_at: Option<Instant>,
    /// The kept copies were pruned this run.
    pruned: bool,
    /// When the outboxes were last looked through for notes to build (at most once a second, so a
    /// folder that cannot be read just now is not tried every frame).
    built_at: Option<Instant>,
}

impl SyncedFolders {
    /// Ask for a manifest of `id` now (the Settings row's "Send now", a folder just placed).
    pub fn manifest_now(&mut self, id: &str) {
        self.manifest_due.insert(id.to_string());
    }

}

/// Make sure the synced folders of the identity unlocked now are loaded. False while no identity
/// is unlocked.
pub(crate) fn ensure(gs: &mut GuiState) -> bool {
    if gs.profile.profile_public_key.is_empty() {
        return false;
    }
    if gs.tools.synced_folders.state.as_ref().is_some_and(|s| s.identity() == gs.profile.profile_public_key) {
        return true;
    }
    let Some(keys) = gs.identity.identity_keys.as_ref() else { return false };
    // Test builds never read or write the person's real state (a test sets its own).
    #[cfg(not(test))]
    let state = Synced::load(keys, &gs.profile.profile_public_key, &home());
    #[cfg(test)]
    let state = {
        let _ = keys;
        Synced::in_memory(&gs.profile.profile_public_key)
    };
    gs.tools.synced_folders = SyncedFolders { state: Some(state), ..SyncedFolders::default() };
    true
}

// ---------------------------------------------------------------------------------------------
// The folder on disk
// ---------------------------------------------------------------------------------------------

/// Write `bytes` to `file` so a crash at any moment leaves the whole old file or the whole new one,
/// as `humanity_core::atomic_write` does, but through a temporary file of this feature's own
/// (`.hum-sync-<random>.tmp`, never carried): that one's `<name>.tmp` would pass the 255-byte limit
/// for a long name, and in a synced folder would write over (then rename away) a person's own file
/// that happens to be called `<name>.tmp`.
fn write_safely(file: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let tmp = file.with_file_name(format!("{}-{}.tmp", sf::OWN_PREFIX, humanity_core::text::prefix(&sf::random_id(), 16)));
    let staged = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()
    })();
    if let Err(e) = staged {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("could not write {}: {e}", file.display()));
    }
    // Retried briefly: on Windows another program (an antivirus scan) can hold the target a moment.
    let mut last = None;
    for attempt in 0..5u32 {
        match std::fs::rename(&tmp, file) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last = Some(e);
                std::thread::sleep(Duration::from_millis(10 << attempt));
            }
        }
    }
    let _ = std::fs::remove_file(&tmp);
    Err(format!("could not replace {}: {}", file.display(), last.map(|e| e.to_string()).unwrap_or_default()))
}

/// A placed folder as the merge reads and writes it.
pub(crate) struct FolderDisk {
    root: PathBuf,
    kept: PathBuf,
    /// Does the disk under this folder treat `A.md` and `a.md` as one file? Asked of the disk
    /// itself ([`ignores_case_at`]), not assumed from the system: a Linux folder on a USB stick
    /// (exFAT, FAT) or a casefold folder ignores case too.
    ignores_case: bool,
}

/// Does the disk under `root` ignore letter case? An entry whose name changes with case is looked
/// up by its name in the other case: found means the disk ignores case. A folder with no such entry
/// yet is judged by the system (Windows and macOS ignore case by default). [`FolderDisk::named`]
/// never relies on this: it asks the disk for every name it is not sure of.
fn ignores_case_at(root: &Path) -> bool {
    let flip = |c: char| if c.is_ascii_lowercase() { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() };
    for entry in std::fs::read_dir(root).into_iter().flatten().flatten().take(64) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let flipped: String = name.chars().map(flip).collect();
        if flipped != name {
            return root.join(flipped).exists();
        }
    }
    cfg!(windows) || cfg!(target_os = "macos")
}

/// What a path names in the folder, letter case judged.
#[derive(Debug, PartialEq, Eq)]
enum Named {
    /// A file or folder by exactly that name is there.
    Exact,
    /// Nothing is there by that name, in any letter case.
    Missing,
    /// On a disk that ignores case, something whose name differs only in letter case is there.
    OtherCase,
}

impl FolderDisk {
    pub(crate) fn new(folder_id: &str, root: &str) -> FolderDisk {
        let root = PathBuf::from(root);
        let ignores_case = ignores_case_at(&root);
        FolderDisk { root, kept: home().join("kept").join(folder_id), ignores_case }
    }

    /// The file `path` names, or an error when the folder is not there or any part of the path
    /// under it is a link (a note never writes through one).
    fn target(&self, path: &str) -> Result<PathBuf, String> {
        if !sf::path_ok(path) {
            return Err(format!("{path} is not a path a folder may hold"));
        }
        if !self.root.is_dir() {
            return Err(format!("{} is not a folder", self.root.display()));
        }
        let mut at = self.root.clone();
        for part in path.split('/') {
            at.push(part);
            if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(format!("{} is a link", at.display()));
            }
        }
        Ok(at)
    }

    /// Is `path` there by exactly that name? Each folder on the way is listed, since asking a disk
    /// that ignores case for `Notes.md` finds `notes.md`; where only a name differing in case is
    /// listed, the disk itself is asked whether our name reaches it (any system, any disk).
    fn named(&self, path: &str) -> Result<Named, String> {
        let mut at = self.root.clone();
        for part in path.split('/') {
            let entries = match std::fs::read_dir(&at) {
                Ok(e) => e,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Named::Missing),
                Err(e) => return Err(format!("{} could not be listed: {e}", at.display())),
            };
            let mut other = false;
            let mut exact = false;
            for entry in entries {
                let name = entry.map_err(|e| format!("{} could not be listed: {e}", at.display()))?.file_name();
                let name = name.to_string_lossy();
                if name == part {
                    exact = true;
                    break;
                }
                other |= name.to_lowercase() == part.to_lowercase();
            }
            if !exact {
                return Ok(if other && at.join(part).exists() { Named::OtherCase } else { Named::Missing });
            }
            at.push(part);
        }
        Ok(Named::Exact)
    }

    /// Copy what is at `file` to `<kept>/<now in ms>/<path>` before it is replaced or removed (the
    /// path keeps its own names, so a long one still fits; `<ms>-1` and on when that millisecond
    /// already kept this path). An error when the copy cannot be made: then the file is not touched.
    fn keep(&self, path: &str, file: &Path) -> Result<(), String> {
        let bytes = std::fs::read(file).map_err(|e| format!("{path} could not be read to keep a copy: {e}"))?;
        let ms = now_ms();
        let mut copy = sf::file_under(&self.kept.join(ms.to_string()), path);
        let mut n = 1;
        while copy.exists() {
            copy = sf::file_under(&self.kept.join(format!("{ms}-{n}")), path);
            n += 1;
        }
        if let Some(dir) = copy.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("could not make {}: {e}", dir.display()))?;
        }
        write_safely(&copy, &bytes).map_err(|e| format!("a copy of {path} could not be kept: {e}"))
    }
}

impl Disk for FolderDisk {
    fn read(&self, path: &str) -> Result<Option<Vec<u8>>, String> {
        let file = self.target(path)?;
        if self.named(path)? != Named::Exact {
            return Ok(None);
        }
        match std::fs::read(&file) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{} could not be read: {e}", file.display())),
        }
    }

    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        let file = self.target(path)?;
        match self.named(path)? {
            Named::OtherCase => return Err(format!("a file whose name differs from {path} only in letter case is there")),
            Named::Exact if file.is_file() => {
                if std::fs::read(&file).is_ok_and(|old| old == bytes) {
                    return Ok(());
                }
                self.keep(path, &file)?;
            }
            Named::Exact => return Err(format!("{} is not a file", file.display())),
            Named::Missing => {}
        }
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("could not make {}: {e}", dir.display()))?;
        }
        write_safely(&file, bytes)
    }

    fn remove(&mut self, path: &str) -> Result<(), String> {
        let file = self.target(path)?;
        if self.named(path)? != Named::Exact || !file.is_file() {
            return Ok(());
        }
        self.keep(path, &file)?;
        std::fs::remove_file(&file).map_err(|e| format!("could not remove {}: {e}", file.display()))
    }

    fn ignores_case(&self) -> bool {
        self.ignores_case
    }
}

/// A folder not placed here: nothing is read or written (its notes are ignored anyway).
struct NoDisk;

impl Disk for NoDisk {
    fn read(&self, _: &str) -> Result<Option<Vec<u8>>, String> {
        Err("this folder is not placed on this computer".into())
    }
    fn write(&mut self, _: &str, _: &[u8]) -> Result<(), String> {
        Err("this folder is not placed on this computer".into())
    }
    fn remove(&mut self, _: &str) -> Result<(), String> {
        Err("this folder is not placed on this computer".into())
    }
    fn ignores_case(&self) -> bool {
        false
    }
}

/// Drop kept copies older than [`KEPT_FOR`] (once a run): each change's copies are in a folder
/// named by the time in milliseconds it was kept.
fn prune_kept() {
    let Ok(folders) = std::fs::read_dir(home().join("kept")) else { return };
    let now = now_ms();
    for folder in folders.flatten() {
        let Ok(times) = std::fs::read_dir(folder.path()) else { continue };
        for time in times.flatten() {
            let kept_at = time.file_name().to_string_lossy().split('-').next().and_then(|t| t.parse::<u64>().ok());
            if kept_at.is_some_and(|t| now.saturating_sub(t) > KEPT_FOR.as_millis() as u64) {
                let _ = std::fs::remove_dir_all(time.path());
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Reading the folders (the worker thread)
// ---------------------------------------------------------------------------------------------

/// Read one folder: every file carried, hashed, by path; files over the limits, or not readable
/// just now, are listed but not judged. A folder inside it that cannot be listed (a permission; at a
/// drive's root, `System Volume Information`) is named in `unreadable` and its files are left as
/// they are. An error when the folder itself cannot be listed: then nothing is judged deleted (a
/// folder that could not be listed is not a folder whose files were all removed).
fn read_folder(root: &Path, limits: Limits, now: u64) -> Result<Read, String> {
    if !root.is_dir() {
        return Err(humanity_core::i18n::tf("settings.synced.why_gone", &[("path", &root.display())]));
    }
    let mut listed = Vec::new();
    let mut not_carried = Vec::new();
    let mut unreadable = Vec::new();
    let mut count = 0usize;
    let mut bytes_total = 0u64;
    // (folder on disk, its path inside the synced folder, depth)
    let mut stack = vec![(root.to_path_buf(), String::new(), 0usize)];
    while let Some((dir, rel, depth)) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
            Err(e) if depth == 0 => return Err(humanity_core::i18n::tf("settings.synced.why_unread", &[("path", &dir.display()), ("why", &e)])),
            // Removed between the listing and now: it is gone, as the reading says.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => {
                unreadable.push(rel);
                continue;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(e) if depth == 0 => return Err(humanity_core::i18n::tf("settings.synced.why_unread", &[("path", &dir.display()), ("why", &e)])),
                Err(_) => {
                    unreadable.push(rel.clone());
                    break;
                }
            };
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
            let meta = match std::fs::symlink_metadata(entry.path()) {
                Ok(m) => m,
                // Removed between the listing and now: it is gone, as the reading says.
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => {
                    unreadable.push(path);
                    continue;
                }
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                // A file in it would have at most DEPTH_MAX names (deeper ones are never held).
                if depth + 2 <= sf::DEPTH_MAX && !name.starts_with(sf::OWN_PREFIX) {
                    stack.push((entry.path(), path, depth + 1));
                }
                continue;
            }
            if !meta.is_file() || !sf::path_ok(&path) {
                continue;
            }
            let at = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64).unwrap_or(now);
            let size = meta.len();
            let over = size > limits.file_max_bytes || count + 1 > limits.folder_max_files || bytes_total + size > limits.folder_max_bytes;
            if over {
                not_carried.push(path.clone());
                listed.push(Listed { path, content: None, at });
                continue;
            }
            // Written in the last moments: judged next time, when it is whole.
            if now.saturating_sub(at) < BUSY_MS {
                listed.push(Listed { path, content: None, at });
                continue;
            }
            let Ok(bytes) = std::fs::read(entry.path()) else {
                listed.push(Listed { path, content: None, at });
                continue;
            };
            count += 1;
            bytes_total += bytes.len() as u64;
            listed.push(Listed { path, content: Some((sf::hash_of(&bytes), bytes.len() as u64)), at });
        }
    }
    listed.sort_by(|a, b| a.path.cmp(&b.path));
    not_carried.sort();
    unreadable.sort();
    Ok(Read { listed, not_carried, unreadable })
}

/// Start a reading of every placed folder on a worker thread, when one is due and none is running.
fn start_scan(gs: &mut GuiState, now: Instant) {
    let rt = &mut gs.tools.synced_folders;
    if rt.scan.is_some() {
        return;
    }
    if rt.last_scan.is_some_and(|t| now.saturating_duration_since(t) < Duration::from_secs(rt.limits.scan_seconds)) {
        return;
    }
    // Read again at every start, so an edit to the file takes effect within one reading.
    rt.limits = Limits::load();
    let limits = rt.limits;
    let arrivals = rt.arrivals;
    let Some(state) = rt.state.as_ref() else { return };
    let jobs: Vec<(String, PathBuf)> = state.folders.iter().filter(|f| f.placed()).map(|f| (f.id.clone(), PathBuf::from(&f.path))).collect();
    rt.last_scan = Some(now);
    if jobs.is_empty() {
        return;
    }
    let (tx, rx) = mpsc::channel();
    let started = std::thread::Builder::new().name("synced-folders-scan".into()).spawn(move || {
        let at = now_ms();
        let out: Vec<ScanResult> = jobs.into_iter().map(|(id, root)| {
            let read = read_folder(&root, limits, at);
            (id, root, read)
        }).collect();
        let _ = tx.send((arrivals, out));
    });
    match started {
        Ok(_) => rt.scan = Some(rx),
        Err(e) => log::warn!("[synced] the folder reading could not start: {e}"),
    }
}

/// Take in a finished reading, if one is back.
fn collect_scan(gs: &mut GuiState) {
    let rt = &mut gs.tools.synced_folders;
    let Some(rx) = rt.scan.as_ref() else { return };
    let (started_at, results) = match rx.try_recv() {
        Ok(r) => r,
        Err(mpsc::TryRecvError::Empty) => return,
        Err(mpsc::TryRecvError::Disconnected) => {
            rt.scan = None;
            return;
        }
    };
    rt.scan = None;
    if started_at != rt.arrivals {
        // A change from my other device was written while this reading ran: read again at once.
        rt.last_scan = None;
        return;
    }
    let Some(state) = rt.state.as_mut() else { return };
    let now = now_ms();
    let dev = state.dev.clone();
    let mut changed = false;
    for (id, root, result) in results {
        let Some(folder) = state.folder_mut(&id) else { continue };
        // Declined, or placed somewhere else, while the reading ran: not this folder's reading.
        if !folder.placed() || PathBuf::from(&folder.path) != root {
            continue;
        }
        match result {
            Err(e) => folder.status.error = Some(e),
            Ok(read) => {
                folder.status.error = None;
                folder.status.too_big = read.not_carried;
                folder.status.unreadable = read.unreadable.clone();
                let first = !folder.scanned;
                changed |= sf::take_scan(folder, &read.listed, &read.unreadable, now, &dev);
                if first {
                    rt.manifest_due.insert(id.clone());
                }
            }
        }
    }
    if changed {
        state.save();
    }
}

// ---------------------------------------------------------------------------------------------
// Sending
// ---------------------------------------------------------------------------------------------

/// Build the next notes to go: what the folders' outboxes hold first, then the manifests asked for
/// (so a device that answers my manifest has my versions already, and sends only what is newer).
fn build_ready(gs: &mut GuiState, now: Instant) {
    let rt = &mut gs.tools.synced_folders;
    if rt.built_at.is_some_and(|t| now.saturating_duration_since(t) < Duration::from_secs(1)) {
        return;
    }
    rt.built_at = Some(now);
    let Some(state) = rt.state.as_mut() else { return };
    let dev = state.dev.clone();
    let mut stale: Vec<(String, String)> = Vec::new();
    for f in state.folders.iter().filter(|f| f.placed() && f.scanned) {
        if rt.ready.len() >= READY_MAX {
            break;
        }
        let disk = FolderDisk::new(&f.id, &f.path);
        let mut parts = Vec::new();
        let mut done = Vec::new();
        for path in &f.outbox {
            if rt.in_flight.contains(&(f.id.clone(), path.clone())) {
                continue;
            }
            match sf::current_parts(f, path, &disk) {
                Ok(Some(p)) => {
                    parts.extend(p);
                    let vid = f.files.get(path).map(|v| v.vid.clone()).unwrap_or_default();
                    done.push((f.id.clone(), path.clone(), vid));
                    rt.in_flight.insert((f.id.clone(), path.clone()));
                }
                // The file no longer holds that version: the next reading makes the new one.
                Ok(None) => stale.push((f.id.clone(), path.clone())),
                // The folder cannot be read just now: it stays queued for a later try.
                Err(_) => {}
            }
            if parts.len() >= READY_MAX {
                break;
            }
        }
        let notes = sf::version_notes(&f.id, &f.name, parts);
        let last = notes.len().saturating_sub(1);
        for (i, text) in notes.into_iter().enumerate() {
            let done = if i == last { std::mem::take(&mut done) } else { Vec::new() };
            rt.ready.push_back(Ready { text, done });
        }
    }
    for (id, path) in stale {
        if let Some(f) = state.folder_mut(&id) {
            f.outbox.retain(|p| p != &path);
        }
    }
    let due: Vec<String> = rt.manifest_due.drain().collect();
    for id in due {
        let Some(f) = state.folder(&id).filter(|f| f.placed() && f.scanned) else { continue };
        for text in sf::manifest_notes(&f.id, &f.name, &dev, &sf::haves_of(f)) {
            rt.ready.push_back(Ready { text, done: Vec::new() });
        }
        rt.manifest_at.insert(id, now);
    }
}

/// Send what is ready, at the server's pace, once this connection's mailbox has been read and
/// while a server is connected (sealing a note costs keys and a signature: never done for a note
/// that cannot go).
fn send_due(gs: &mut GuiState, now: Instant) {
    if !crate::engine::dm::mailbox_read(gs) || crate::engine::block::my_mailboxes(gs) == 0 {
        return;
    }
    if gs.tools.synced_folders.ready.is_empty() {
        build_ready(gs, now);
    }
    let mut finished = Vec::new();
    while let Some(front) = gs.tools.synced_folders.ready.front() {
        if !gs.chat.pass_pacer.has(1, now) {
            break;
        }
        let Some((put, _id)) = crate::engine::block::note_put_text(gs, &front.text, now_ms()) else { break };
        let text = put.to_string();
        if text.len() > crate::gui::org_mail::FRAME_MAX {
            // The packer keeps every note far below this; never send a frame the relay would end the
            // connection for.
            log::error!("[synced] a note of {} bytes was not sent: over the frame limit", text.len());
            gs.tools.synced_folders.ready.pop_front();
            continue;
        }
        if crate::engine::block::to_my_mailboxes(gs, &text) == 0 {
            break;
        }
        gs.chat.pass_pacer.spend(1, now);
        if let Some(sent) = gs.tools.synced_folders.ready.pop_front() {
            finished.extend(sent.done);
        }
    }
    if finished.is_empty() {
        return;
    }
    let rt = &mut gs.tools.synced_folders;
    let Some(state) = rt.state.as_mut() else { return };
    for (id, path, vid) in finished {
        rt.in_flight.remove(&(id.clone(), path.clone()));
        if let Some(f) = state.folder_mut(&id) {
            // Only the version that went leaves the outbox: a newer change made meanwhile stays.
            if f.files.get(&path).is_some_and(|v| v.vid == vid) {
                f.outbox.retain(|p| p != &path);
            }
        }
    }
    state.save();
}

/// Every frame: take in a finished reading, start the next, send what waits.
pub(crate) fn pump(gs: &mut GuiState, now: Instant) {
    // Loaded for the identity unlocked now (again after another is unlocked); nothing while none is.
    if !ensure(gs) {
        return;
    }
    if !gs.tools.synced_folders.state.as_ref().is_some_and(|s| !s.folders.is_empty()) {
        return;
    }
    if !gs.tools.synced_folders.pruned {
        gs.tools.synced_folders.pruned = true;
        prune_kept();
    }
    collect_scan(gs);
    start_scan(gs, now);
    send_due(gs, now);
}

/// A new connection's mailbox has been read: a round of manifests, at most every ten minutes.
pub(crate) fn on_mailbox_read(gs: &mut GuiState) {
    let now = Instant::now();
    let rt = &mut gs.tools.synced_folders;
    if rt.round_at.is_some_and(|t| now.saturating_duration_since(t) < ROUND_EVERY) {
        return;
    }
    let Some(state) = rt.state.as_ref() else { return };
    let ids: Vec<String> = state.folders.iter().filter(|f| f.placed() && f.scanned).map(|f| f.id.clone()).collect();
    if ids.is_empty() {
        return;
    }
    rt.round_at = Some(now);
    rt.manifest_due.extend(ids);
}

// ---------------------------------------------------------------------------------------------
// Arrival
// ---------------------------------------------------------------------------------------------

/// An opened, signature-checked DM: true when it is a synced-folder note, which is never stored,
/// listed or shown. One from me to me is taken in; one from anyone else is dropped unread.
pub(crate) fn screens_dm(gs: &mut GuiState, inner: &DmInner) -> bool {
    if !sf::is_note(&inner.text) {
        return false;
    }
    let me = gs.profile.profile_public_key.clone();
    if me.is_empty() || inner.from != me || inner.to != me {
        log::warn!("a synced-folder note not from us to us was dropped unread");
        return true;
    }
    if !ensure(gs) {
        return true;
    }
    let Some(note) = sf::parse_note(&inner.text) else { return true };
    let now = Instant::now();
    let rt = &mut gs.tools.synced_folders;
    let Some(state) = rt.state.as_mut() else { return true };
    let root = state.folder(&note.folder).filter(|f| f.placed()).map(|f| f.path.clone());
    let folder_id = note.folder.clone();
    let arrival = match root {
        Some(root) => sf::take_note(state, note, &mut FolderDisk::new(&folder_id, &root), now_ms()),
        None => sf::take_note(state, note, &mut NoDisk, now_ms()),
    };
    if arrival.offered {
        log::info!("[synced] another device of mine keeps a folder in step; offered on Settings > Data > Storage");
    }
    if arrival.ask_now || (arrival.send_manifest && rt.manifest_at.get(&folder_id).is_none_or(|t| now.saturating_duration_since(*t) >= ANSWER_EVERY)) {
        rt.manifest_due.insert(folder_id);
    }
    if arrival.changed {
        state.save();
        rt.arrivals += 1;
    }
    true
}

// ---------------------------------------------------------------------------------------------
// What the Settings rows do
// ---------------------------------------------------------------------------------------------

/// Check a folder path a person typed: an absolute path to a folder that exists, or one that can be
/// made. The folder as it will be kept, or why not.
pub(crate) fn checked_root(typed: &str) -> Result<String, String> {
    let typed = typed.trim().trim_matches('"');
    if typed.is_empty() {
        return Err(String::new());
    }
    let p = PathBuf::from(typed);
    if !p.is_absolute() {
        return Err("not_absolute".into());
    }
    if p.exists() && !p.is_dir() {
        return Err("not_folder".into());
    }
    if !p.exists() {
        std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
    }
    Ok(p.to_string_lossy().into_owned())
}

/// Add a folder made on this device. Its first reading follows within seconds, then its manifest
/// tells my other devices about it.
pub(crate) fn add(gs: &mut GuiState, name: &str, root: &str) -> Option<String> {
    if !ensure(gs) {
        return None;
    }
    let state = gs.tools.synced_folders.state.as_mut()?;
    let id = state.add(name, root);
    state.save();
    gs.tools.synced_folders.last_scan = None;
    Some(id)
}

/// Place an offered (or earlier declined) folder at `root` here.
pub(crate) fn place(gs: &mut GuiState, id: &str, root: &str) {
    if !ensure(gs) {
        return;
    }
    if let Some(state) = gs.tools.synced_folders.state.as_mut() {
        if state.place(id, root) {
            state.save();
        }
    }
    gs.tools.synced_folders.last_scan = None;
}

/// Stop syncing a folder here; every file stays where it is.
pub(crate) fn decline(gs: &mut GuiState, id: &str) {
    if !ensure(gs) {
        return;
    }
    let rt = &mut gs.tools.synced_folders;
    rt.in_flight.retain(|(f, _)| f != id);
    rt.ready.retain(|r| !r.text.contains(id));
    if let Some(state) = rt.state.as_mut() {
        if state.decline(id) {
            state.save();
        }
    }
}

#[cfg(test)]
#[path = "synced_folders_tests.rs"]
mod tests;
