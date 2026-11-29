//! Smaller updates: only the files that changed, then the program alone (2026-11-28; docs/design/
//! platforms.md, rung A2, "Smaller updates"). The operator, approving it that day: "Especially that
//! smaller downloads. No point in redownloading everything if we only need 1 or 2 things."
//!
//! MEASURED THAT DAY (v0.1574.0's APK, its central directory read with an HTTP range, and the data
//! manifests of v0.1565.0 to v0.1574.0): the phone APK is 169.0 MB, of which the program
//! (libhumanity_engine.so, 124.6 MB, deflated to 42.8 MB; classes.dex a few kilobytes) is 25% and
//! the page files are 124.6 MB (160.1 MB unpacked; two map packs of 82.6 MB that never changed in
//! those nine releases among them). Between consecutive releases a median of 12 files changed, 10.9 MB
//! (most of it the Library's 9.4 MB search index when the Library changed; 1.1 MB when it did not).
//! Every one of the fourteen releases from v0.1560.0 changed the program too, so the program alone
//! is what most updates need, and a release that changes only files needs no program at all.
//!
//! THE WAY GAME PATCHERS DO IT, here: the release's data manifest (`data-manifest-v<version>.json`,
//! scripts/gen-data-manifest.js) lists every file the release carries with its size and SHA-256; the
//! release's SIGNED manifest (release-manifest.json, the project's release keys, the desktop
//! updater's own check) lists the data manifest's SHA-256, so every file's hash is vouched for by the
//! signature through it, never by an unsigned place alone. The app compares the files it holds with
//! the list ([`plan`]: content-addressed, by size and then SHA-256, so it never trusts a record of its
//! own that could go stale), fetches only the ones that differ ([`stage`]: one at a time, each
//! continued where it stopped by super::fetch, each checked against its hash before it is kept, into
//! a staging folder beside the updates), and then fetches the program alone: the release's update APK
//! (`HumanityOS-android-arm64-update.apk`, the APK without its page files, android/build-apk.sh),
//! checked against the signed manifest's hash for it. A release whose program is the one running (the
//! signed manifest's `program` fingerprint, scripts/lib/program-fingerprint.js, the same as the
//! running version's) needs no APK at all: its files alone are the update.
//!
//! WRITTEN SO A STOP HALFWAY LEAVES A WORKING APP: nothing is written into the app's own folder while
//! files arrive; they wait in `updates/data-<version>/files/`. Only when all of them are there and
//! checked is the folder marked ready ([`READY_NAME`], written whole by a rename). The files take
//! their places at the next start of the program they belong to ([`commit_at_start`], before
//! anything reads them: src/android.rs), each moved by a rename, and a start that dies part-way
//! finishes the move at the next start (the ready mark stays until every file is in place). So the app
//! runs either the old files or the new ones with the program each belongs to, never a half-written
//! file.
//!
//! WHAT IT LEAVES TO OTHERS: the data files compiled into the program (`compiled_in` in the data
//! manifest: crates/humanity-core/src/embedded_data.rs EMBEDDED_KEYS) are the program's, and its data
//! folder refresh writes them at its first start, keeping a person's edits (crates/humanity-core/src/
//! storage/refresh.rs); the program fingerprint covers them, so a release that changes one of them
//! is a program release. Files only the 3D world reads (`world`) are skipped on a phone, which has no
//! 3D world yet (scripts/lib/release-files.js PHONE_LEFT_OUT).
//!
//! WHERE FILES COME FROM: GitHub's raw file host at the release's tag ([`SOURCE`]), which serves every
//! file of the tagged tree, gzipped for text, and answers ranges. The hash decides what is kept, so a
//! source is trusted for nothing; "download from our own servers" (the next approved improvement)
//! adds a source to the list [`stage`] takes.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::fetch;

/// Where the files of a tagged release are fetched: `<SOURCE>/<tag>/<path>`.
pub const SOURCE: &str = "https://raw.githubusercontent.com/Shaostoul/Humanity";
/// The update APK: the program alone, the APK without its page files (android/build-apk.sh).
pub const UPDATE_APK_NAME: &str = "HumanityOS-android-arm64-update.apk";
/// The start of a staging folder's name in the updates folder: `data-<version>`.
pub const STAGING_PREFIX: &str = "data-";
/// The mark of a staging folder whose files have all arrived and been checked.
pub const READY_NAME: &str = "ready.json";
/// The folder inside a staging folder that holds the files, at their paths.
pub const FILES_DIR: &str = "files";
/// In the updates folder: the release whose files this program runs on, after a release that changed
/// only files ([`DataVersion`]).
pub const DATA_VERSION_NAME: &str = "data-version.json";
/// In the updates folder: the version a start just moved files in for, so the line says "Updated to"
/// once ([`take_updated`]).
pub const UPDATED_NAME: &str = "data-updated.txt";
/// The most a data manifest is read: v0.1574.0's is 0.9 MB without its per-file addresses (2.1 MB
/// with them, before 2026-11-28), so 16 MiB leaves room for many times the files.
pub const MANIFEST_MAX_BYTES: u64 = 16 * 1024 * 1024;
/// The most changed files a program release fetches one by one before the whole APK is the better
/// download ([`make_plan`]): the emoji pack's arrival changed 4,500 at once.
pub const MAX_FILES: usize = 2000;

/// One file of a release, as its data manifest lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataFile {
    /// Relative, '/'-separated: `data/i18n/en.json`.
    pub path: String,
    pub size: u64,
    /// Lowercase hex SHA-256 of the file.
    pub sha256: String,
    /// Only the 3D world reads it (a phone skips it).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub world: bool,
    /// Compiled into the program too: the program's data folder refresh writes it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub compiled_in: bool,
}

/// A release's data manifest: the parts the app reads.
#[derive(Debug, Clone, Deserialize)]
pub struct DataManifest {
    pub version: String,
    pub files: Vec<DataFile>,
}

/// Whether `rel` is a path that stays inside the folder it is joined to: relative, '/'-separated, no
/// empty, `.` or `..` part, no backslash or drive colon. The same rule src/android.rs applies to the
/// APK's file list.
pub fn safe_path(rel: &str) -> bool {
    !rel.is_empty()
        && !rel.starts_with('/')
        && !rel.contains('\\')
        && !rel.contains(':')
        && rel.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
}

/// The data manifest's bytes as a manifest, only when their SHA-256 is `signed_sha256` (the signed
/// release manifest's, so every file hash it lists is vouched for by the release keys), it is of
/// `version`, and every path stays inside the app's folder.
pub fn parse_manifest(bytes: &[u8], signed_sha256: &str, version: &str) -> Result<DataManifest, String> {
    let got = humanity_protocol::release_signature::sha256_hex(bytes);
    if !got.eq_ignore_ascii_case(signed_sha256) {
        return Err(format!("the data manifest's SHA-256 is {got}, not the {signed_sha256} the signed release manifest names"));
    }
    let manifest: DataManifest = serde_json::from_slice(bytes).map_err(|e| format!("the data manifest does not read: {e}"))?;
    if manifest.version.trim_start_matches('v') != version.trim_start_matches('v') {
        return Err(format!("the data manifest is of {}, not {version}", manifest.version));
    }
    if let Some(bad) = manifest.files.iter().find(|f| !safe_path(&f.path) || f.sha256.len() != 64) {
        return Err(format!("the data manifest lists a path that leaves the app's folder, or a hash that is not one: {:?}", bad.path));
    }
    Ok(manifest)
}

/// The files to fetch, and their bytes ([`plan`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Wanted {
    pub files: Vec<DataFile>,
    pub bytes: u64,
}

/// The SHA-256 of the file at `path`, lowercase hex (None when it cannot be read).
pub fn file_sha256(path: &Path) -> Option<String> {
    use sha2::{Digest, Sha256};
    let mut file = std::fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(hex::encode(hasher.finalize()))
}

/// Whether the file at `path` is already `f`: the same size (read from the disk, never from a record),
/// then the same SHA-256.
fn holds(path: &Path, f: &DataFile) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == f.size) && file_sha256(path).is_some_and(|h| h.eq_ignore_ascii_case(&f.sha256))
}

/// Which of the manifest's files the app's folder `root` does not hold as listed: absent, another
/// size, or other bytes. Skipped: the files compiled into the program (its refresh writes them), and
/// with `skip_world` (a phone) the files only the 3D world reads.
pub fn plan(manifest: &DataManifest, root: &Path, skip_world: bool) -> Wanted {
    let mut wanted = Wanted::default();
    for f in &manifest.files {
        if f.compiled_in || (skip_world && f.world) {
            continue;
        }
        if !holds(&root.join(&f.path), f) {
            wanted.bytes += f.size;
            wanted.files.push(f.clone());
        }
    }
    wanted
}

/// `path` percent-encoded for a URL, each '/'-separated part on its own (the release's paths are plain
/// today, 2026-11-28; this keeps a future one with a space or an accent fetchable).
fn encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for b in path.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Where a file of the release `tag` is fetched from `source`.
pub fn file_url(source: &str, tag: &str, path: &str) -> String {
    format!("{}/{}/{}", source.trim_end_matches('/'), encode_path(tag), encode_path(path))
}

/// The staging folder of `version` in the updates folder `updates`.
pub fn staging_dir(updates: &Path, version: &str) -> PathBuf {
    updates.join(format!("{STAGING_PREFIX}{}", version.trim_start_matches('v')))
}

/// What a staging folder's ready mark says: the release the files are of, the program version they
/// are for (the release itself when it brings a program; the running one when it changes only files),
/// and every file with its hash; and the files whose copy in the app's folder is the person's own edit
/// (2026-11-29, desktop.rs `plan`): the update still puts its version in place, and the person's copy
/// is kept in [`KEPT_EDITS_DIR`] instead of being thrown away.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Ready {
    pub version: String,
    pub program: String,
    pub files: Vec<DataFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keep_edits: Vec<String>,
}

/// Beside the app's data folder: the person's own copies of files an update replaced, one folder per
/// release (`kept-edits/v<version>/<path>`), so "Your files stay" holds for a file they edited.
pub const KEPT_EDITS_DIR: &str = "kept-edits";
/// In the updates folder: how many of the person's edited files a start kept, and where, for the line
/// to say once ([`take_kept`]).
pub const KEPT_NAME: &str = "data-kept.txt";

/// In a desktop's updates folder: what its folder holds ([`Held`]).
pub const HELD_NAME: &str = "data-held.json";

/// What a desktop's folder holds of the files an update looks after (the critic's fourth and fifth
/// looks, 2026-11-29: the desktop planned against the RUNNING release, so a sync that was skipped, or a
/// held version rolled back after its files moved in, left files no later update would correct).
/// `base_files`: the files of the release the install came with, from that release's data manifest,
/// read at the first update while `base` still names the release (desktop.rs `held_files`); a release
/// whose data manifest cannot be had (never published) leaves it empty for good, and then a differing
/// file the record cannot account for is replaced with a copy kept. `files`: the SHA-256 of each file
/// an update wrote. A file whose bytes match `files`, else `base_files`, is untouched; any other bytes
/// are the person's; a file an update wrote that is gone was removed by the person (desktop.rs `plan`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Held {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(default)]
    pub base_files: BTreeMap<String, String>,
    #[serde(default)]
    pub files: BTreeMap<String, String>,
}

impl Held {
    /// What the folder held untouched at `path`, as far as the record knows: what an update wrote, else
    /// what the install came with.
    pub fn expected(&self, path: &str) -> Option<&String> {
        self.files.get(path).or_else(|| self.base_files.get(path))
    }
}

/// The record of what a desktop's folder holds, when there is one that reads.
pub fn held_of(updates: &Path) -> Option<Held> {
    serde_json::from_slice(&std::fs::read(updates.join(HELD_NAME)).ok()?).ok()
}

/// Write the record of what a desktop's folder holds, whole.
pub fn write_held(updates: &Path, held: &Held) -> Result<(), String> {
    std::fs::create_dir_all(updates).map_err(|e| format!("{}: {e}", updates.display()))?;
    write_whole(&updates.join(HELD_NAME), &serde_json::to_vec_pretty(held).unwrap_or_default())
}

/// In a desktop's updates folder: the copies the last move replaced, one folder per release
/// (`replaced-<version>/files/<path>`, and [`REPLACED_NAME`]), kept until the next move replaces them, so
/// a held version rolled back after its files moved in gets the files before it back ([`put_back`]),
/// the way the exe a swap replaced is kept (desktop.rs `old_exe`).
pub const REPLACED_PREFIX: &str = "replaced-";
/// In a replaced-copies folder: what the move changed ([`Replaced`]).
pub const REPLACED_NAME: &str = "replaced.json";
/// In a desktop's updates folder: the release whose files go back, written when a held version is
/// rolled back (desktop.rs `roll_back`), applied at a start of the version before it ([`put_back_marked`]).
pub const PUT_BACK_NAME: &str = "data-put-back.txt";
/// In a desktop's updates folder: the lock every start's move takes ([`MoveLock`]).
pub const MOVE_LOCK_NAME: &str = "data-move.lock";

/// What a desktop's move changed: the files it replaced (their copies kept), the files it added (none
/// was there), what it wrote at each, and the record of the folder before it. Written down BEFORE any copy moves, and read back by a re-run of the move, so a move that
/// is done twice (a start that died part-way, a removal that failed, two copies of the app at once)
/// never works it out again from a folder half changed (the critic's fifth look).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Replaced {
    pub version: String,
    pub replaced: Vec<String>,
    pub added: Vec<String>,
    /// What the move wrote at each path: a file found otherwise at a put back was edited since.
    #[serde(default)]
    pub wrote: BTreeMap<String, String>,
    pub held_before: Option<Held>,
}

fn replaced_dir(updates: &Path, version: &str) -> PathBuf {
    updates.join(format!("{REPLACED_PREFIX}{}", version.trim_start_matches('v')))
}

/// What the move of `version`'s files changed, when it was written down.
pub fn replaced_of(updates: &Path, version: &str) -> Option<Replaced> {
    serde_json::from_slice(&std::fs::read(replaced_dir(updates, version).join(REPLACED_NAME)).ok()?).ok()
}

/// The lock a desktop's start takes around everything it moves (desktop.rs `commit_at_start`): two
/// copies of the app started at once wait for each other instead of moving the same files together
/// (the critic's fifth look: nothing stopped a second instance). The system's own file lock, so a copy
/// of the app that ends, however it ends, lets it go.
pub struct MoveLock(#[allow(dead_code)] std::fs::File);

impl MoveLock {
    /// Wait for the lock of the updates folder `updates`, and hold it until dropped.
    pub fn take(updates: &Path) -> Result<MoveLock, String> {
        std::fs::create_dir_all(updates).map_err(|e| format!("{}: {e}", updates.display()))?;
        let path = updates.join(MOVE_LOCK_NAME);
        let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        file.lock().map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(MoveLock(file))
    }
}

/// Mark the files of the held `version` to go back (a roll back: desktop.rs `roll_back`).
pub fn mark_put_back(updates: &Path, version: &str) {
    if let Err(e) = std::fs::create_dir_all(updates).and_then(|()| std::fs::write(updates.join(PUT_BACK_NAME), version.trim_start_matches('v'))) {
        log::warn!("Updater: could not mark the files of v{version} to go back ({e}); they stay");
    }
}

/// Whether the files of a held version are still to go back: desktop.rs `sync` plans nothing meanwhile,
/// never against a folder half put back.
pub fn put_back_pending(updates: &Path) -> bool {
    updates.join(PUT_BACK_NAME).is_file()
}

/// At a desktop's start, before anything reads the folder: when a held version was rolled back
/// ([`mark_put_back`]), the files its move brought in go and the copies they replaced come back
/// ([`put_back`]). At any start but the held version's own (its roll back could not take its place: the
/// mark waits): no update plans while the mark is pending (desktop.rs `sync`), so finishing it under a
/// later version converges too (the critic's sixth look: dropping it there left the files already put
/// back counted as the person's edits, stale for good). A put back that stopped part-way goes on at the
/// next start; the mark goes once it is done.
pub fn put_back_marked(updates: &Path, root: &Path, running: &str) {
    let Ok(version) = std::fs::read_to_string(updates.join(PUT_BACK_NAME)) else { return };
    let version = version.trim().to_string();
    if running.trim_start_matches('v') == version {
        return;
    }
    match put_back(updates, root, &version) {
        Ok(n) => {
            log::warn!("Updater: v{version} was held back; the {n} files its update changed are as they were before it");
            if let Err(e) = disk_remove(&updates.join(PUT_BACK_NAME)) {
                log::warn!("Updater: the mark of v{version}'s put back could not be removed ({e}); the next start finds nothing left to do");
            }
        }
        Err(e) => log::warn!("Updater: the files of the held v{version} could not all go back ({e}); the next start goes on, and no update plans meanwhile"),
    }
}

/// Undo a desktop's move of `version`'s files, safe to stop after any disk operation and run again
/// (2026-11-29, the critic's sixth look: a put back that went on after a stop took each file it had
/// already put back, old bytes in place, for an edit, kept it aside and left the place empty). Per file,
/// by what is still to do: a replaced file whose kept copy is still there (in `replaced-<version>/files/`,
/// or beside its place) is not back yet: the file in its place goes (the person's edit since the move,
/// not what the move wrote, is kept first in `kept-edits/v<version>-put-back/`), then the copy goes in; a
/// replaced file whose copy is gone is back already, and is never touched again. An added file still
/// there goes (the person's edit kept first); one gone is done. Then the record of the folder is as it
/// was before the move, and the folder of copies goes. Never through a link. Answers how many files it
/// changed this time; with no copies kept for `version`, nothing.
pub fn put_back(updates: &Path, root: &Path, version: &str) -> Result<usize, String> {
    let dir = replaced_dir(updates, version);
    let Some(r) = replaced_of(updates, version) else { return Ok(0) };
    let base = dir.join(FILES_DIR);
    for rel in r.replaced.iter().chain(&r.added) {
        if !safe_path(rel) || through_link(root, rel) {
            return Err(format!("{rel} leaves the folder or is reached through a link"));
        }
    }
    let kept_root = root.join(KEPT_EDITS_DIR).join(format!("v{}-put-back", r.version));
    let what_it_wrote = |rel: &str, at: &Path| r.wrote.get(rel).is_some_and(|w| file_sha256(at).is_some_and(|h| h.eq_ignore_ascii_case(w)));
    let mut changed = 0usize;
    for rel in &r.replaced {
        let to = root.join(rel);
        let Some(copy) = [base.join(rel), before_of(&to)].into_iter().find(|p| p.is_file()) else { continue };
        if to.is_file() {
            if what_it_wrote(rel, &to) {
                disk_remove(&to).map_err(|e| format!("{}: {e}", to.display()))?;
            } else {
                keep_aside(&to, &kept_root.join(rel)).map_err(|e| format!("{}: {e}", to.display()))?;
            }
        }
        disk_rename(&copy, &to).map_err(|e| format!("{}: {e}", to.display()))?;
        changed += 1;
    }
    for rel in &r.added {
        let to = root.join(rel);
        if !to.is_file() {
            continue;
        }
        if what_it_wrote(rel, &to) {
            disk_remove(&to).map_err(|e| format!("{}: {e}", to.display()))?;
        } else {
            keep_aside(&to, &kept_root.join(rel)).map_err(|e| format!("{}: {e}", to.display()))?;
        }
        changed += 1;
    }
    match &r.held_before {
        Some(h) => write_held(updates, h)?,
        None if updates.join(HELD_NAME).is_file() => disk_remove(&updates.join(HELD_NAME)).map_err(|e| format!("{HELD_NAME}: {e}"))?,
        None => {}
    }
    // Said once: every copy of the person's this put back kept, over every run of it.
    let kept = r.replaced.iter().chain(&r.added).filter(|rel| kept_root.join(rel.as_str()).is_file()).count();
    if kept > 0 {
        note(&updates.join(KEPT_NAME), &format!("{kept}\n{}", kept_root.display()));
    }
    if let Err(e) = disk_remove_dir(&dir) {
        log::warn!("Updater: the copies of v{version} could not be removed ({e}); the next move removes them");
    }
    Ok(changed)
}

/// Why staging stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageError {
    /// Told to stop (mobile data); what arrived is kept.
    Stopped,
    /// The network or the disk; what arrived is kept, for the next attempt to continue.
    Failed(String),
    /// A file whose bytes are not the ones its signed hash names, after one whole fetch: deleted.
    Mismatch { path: String, expected: String, got: String },
}

/// Fetch `files` of the release `tag` into the staging folder `staging`, one at a time, from the
/// first of `sources` (the module docs), each into a `.part` continued where it stopped, checked
/// against its hash (a continued file that does not match is fetched whole once; a whole one that does
/// not is refused), then renamed into place. A file already staged and matching is not fetched again,
/// so staging continues across restarts. When all are in, the ready mark is written, naming `program`.
/// `progress` is told the bytes done of all files and answers whether to go on.
pub fn stage(tag: &str, program: &str, files: &[DataFile], staging: &Path, sources: &[&str], progress: &mut dyn FnMut(u64) -> bool) -> Result<(), StageError> {
    stage_keeping(tag, program, files, &[], staging, sources, progress)
}

/// [`stage`], the ready mark naming `keep_edits`: the files whose replaced copy is the person's own
/// edit, kept when the files move in ([`Ready::keep_edits`]).
pub fn stage_keeping(tag: &str, program: &str, files: &[DataFile], keep_edits: &[String], staging: &Path, sources: &[&str], progress: &mut dyn FnMut(u64) -> bool) -> Result<(), StageError> {
    let source = sources.first().copied().unwrap_or(SOURCE);
    let base = staging.join(FILES_DIR);
    // One agent for every file, so its connections stay open between them (fetch.rs `to_part_with`).
    let agent = fetch::agent();
    let mut done_before = 0u64;
    for f in files {
        if !safe_path(&f.path) {
            return Err(StageError::Failed(format!("refused a path that leaves the app's folder: {}", f.path)));
        }
        let dest = base.join(&f.path);
        if holds(&dest, f) {
            done_before += f.size;
            if !progress(done_before) {
                return Err(StageError::Stopped);
            }
            continue;
        }
        if let Some(dir) = dest.parent() {
            std::fs::create_dir_all(dir).map_err(|e| StageError::Failed(format!("{}: {e}", dir.display())))?;
        }
        let part = PathBuf::from(format!("{}.part", dest.display()));
        let url = file_url(source, tag, &f.path);
        let mut whole_again = false;
        loop {
            let mut file_progress = |share: f32| progress(done_before + (share.clamp(0.0, 1.0) as f64 * f.size as f64) as u64);
            let fetched = fetch::to_part_with(&agent, &url, &part, f.size, &mut file_progress).map_err(|e| if e == fetch::STOPPED { StageError::Stopped } else { StageError::Failed(e) })?;
            if fetched.sha256.eq_ignore_ascii_case(&f.sha256) {
                std::fs::rename(&part, &dest).map_err(|e| StageError::Failed(format!("{}: {e}", dest.display())))?;
                break;
            }
            let _ = std::fs::remove_file(&part);
            if fetched.resumed && !whole_again {
                whole_again = true;
                continue;
            }
            log::warn!("Updater: {} of {tag} does not match its signed hash (listed {}, got {}); deleted", f.path, f.sha256, fetched.sha256);
            return Err(StageError::Mismatch { path: f.path.clone(), expected: f.sha256.clone(), got: fetched.sha256 });
        }
        done_before += f.size;
    }
    // The folder exists even when no file needed fetching (a release of files only whose files the app
    // already holds): its ready mark still says the release is in.
    std::fs::create_dir_all(staging).map_err(|e| StageError::Failed(format!("{}: {e}", staging.display())))?;
    let ready = Ready { version: tag.trim_start_matches('v').to_string(), program: program.trim_start_matches('v').to_string(), files: files.to_vec(), keep_edits: keep_edits.to_vec() };
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec_pretty(&ready).unwrap_or_default()).map_err(StageError::Failed)
}

/// Write `bytes` to `path` whole: beside it first, then renamed over it, so a stop leaves the old file
/// or the new one, never half of one.
fn write_whole(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = PathBuf::from(format!("{}.tmp", path.display()));
    disk_write(&tmp, bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
    disk_rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

// EVERY CHANGE A MOVE, AN UNDO OR A PUT BACK MAKES TO THE DISK goes through these five (2026-11-29, the
// critic's sixth look), so a test can stop the work after any one of them, as a crash or a file held
// open would, and check that the next start converges (data_sync_tests.rs `every_interruption_converges`:
// it stops each after every operation in turn, the record's writes included). Folders are made directly
// (making one twice changes nothing).
#[cfg(test)]
thread_local! {
    /// A test's fault on this thread ([`Fault`]) and the operations counted since it was set.
    static FAULT: std::cell::Cell<Option<Fault>> = const { std::cell::Cell::new(None) };
    static OPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Which disk operations a test makes fail, counted from 1 when it is set ([`fault`]): `alone` fails by
/// itself (a file held open), and from `crash` on every one fails (the app ended there).
#[cfg(test)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fault {
    pub alone: Option<usize>,
    pub crash: Option<usize>,
}

/// Set (or clear) this thread's fault, counting from nothing.
#[cfg(test)]
pub(crate) fn fault(f: Option<Fault>) {
    FAULT.with(|c| c.set(f));
    OPS.with(|o| o.set(0));
}

/// The disk operations done (or failed) since the fault was last set.
#[cfg(test)]
pub(crate) fn disk_ops() -> usize {
    OPS.with(|o| o.get())
}

fn disk_op() -> std::io::Result<()> {
    #[cfg(test)]
    {
        let n = OPS.with(|o| {
            o.set(o.get() + 1);
            o.get()
        });
        if FAULT.with(|c| c.get()).is_some_and(|f| f.alone == Some(n) || f.crash.is_some_and(|at| n >= at)) {
            return Err(std::io::Error::other("a test's fault"));
        }
    }
    Ok(())
}

fn disk_rename(from: &Path, to: &Path) -> std::io::Result<()> {
    disk_op()?;
    std::fs::rename(from, to)
}

fn disk_remove(path: &Path) -> std::io::Result<()> {
    disk_op()?;
    std::fs::remove_file(path)
}

fn disk_remove_dir(path: &Path) -> std::io::Result<()> {
    disk_op()?;
    std::fs::remove_dir_all(path)
}

fn disk_copy(from: &Path, to: &Path) -> std::io::Result<()> {
    disk_op()?;
    std::fs::copy(from, to).map(|_| ())
}

fn disk_write(path: &Path, bytes: impl AsRef<[u8]>) -> std::io::Result<()> {
    disk_op()?;
    std::fs::write(path, bytes)
}

/// The ready mark of the staging folder `staging`, when all its files arrived.
pub fn ready_of(staging: &Path) -> Option<Ready> {
    serde_json::from_slice(&std::fs::read(staging.join(READY_NAME)).ok()?).ok()
}

/// After a release that changed only files: the release whose files this program runs on
/// ([`DATA_VERSION_NAME`]). It names the program too, so it counts only while that program runs (a
/// program update after it makes it moot).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataVersion {
    pub data: String,
    pub program: String,
}

/// The release whose files the running program `running` has, when a release that changed only files
/// was moved in for it and is newer than the program's own version.
pub fn data_version(updates: &Path, running: &str) -> Option<String> {
    let v: DataVersion = serde_json::from_slice(&std::fs::read(updates.join(DATA_VERSION_NAME)).ok()?).ok()?;
    (v.program.trim_start_matches('v') == running.trim_start_matches('v') && super::is_newer(&v.data, running)).then_some(v.data)
}

/// What a start's move did ([`commit`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Commit {
    /// No staging folder was ready for this program.
    Nothing,
    /// The files of this release took their places.
    Moved { version: String, files: usize },
    /// Not every file could be moved; the ready mark stays and the next start goes on.
    Unfinished(String),
}

/// The mark, beside a staging folder's ready mark, that a fresh read of the release's hold let a
/// release of files only through, and when ([`mark_gated`]).
pub const GATED_NAME: &str = "gated.json";

/// How fresh that mark must be for a start to move a release of files only in: two hours. A hold
/// published after the last read and before a start within that window is the residual this cannot
/// close without asking the network before the first frame (written down in platforms.md).
pub const GATE_FRESH_SECS: u64 = 2 * 3600;

/// The seconds since 1970 now (0 if the clock is before it).
pub fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Note, beside the staging folder of `version`, that a fresh read of its hold let it through at `at`
/// (the updater, on the thread that read it: after staging, when the person leaves the app, and on the
/// hourly read; 2026-11-29, the critic's second look: a release of files only held after its download
/// was moved in at the next start with no hold check at all).
pub fn mark_gated(updates: &Path, version: &str, at: u64) {
    let dir = staging_dir(updates, version);
    if dir.is_dir() {
        let mark = serde_json::json!({ "version": version.trim_start_matches('v'), "at": at });
        let _ = write_whole(&dir.join(GATED_NAME), mark.to_string().as_bytes());
    }
}

/// Whether the staging folder `dir` of `version` carries a gate mark no older than [`GATE_FRESH_SECS`]
/// at `now` (and not from the future, a clock set back).
pub fn gated_fresh(dir: &Path, version: &str, now: u64) -> bool {
    let Some(mark) = std::fs::read(dir.join(GATED_NAME)).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) else { return false };
    let at = mark.get("at").and_then(|a| a.as_u64()).unwrap_or(0);
    mark.get("version").and_then(|v| v.as_str()) == Some(version.trim_start_matches('v')) && at <= now && now - at <= GATE_FRESH_SECS
}

/// What a start knows besides the folders ([`commit`]): the holds the app has read and kept (config.json
/// `update_holds`), and the time.
pub struct AtStart<'a> {
    pub held: &'a dyn Fn(&str) -> bool,
    pub now: u64,
    /// A desktop's start (desktop.rs). A program release a kept hold holds has its files dropped too,
    /// not only a release of files only (2026-11-29, the critic: a held release swapped in before its
    /// hold was read had its files moved in at the next start); a phone's installed program keeps its
    /// files, since Android already put that program in place. And a move keeps the copies it replaced
    /// ([`REPLACED_PREFIX`]) and writes what the folder now holds ([`Held`]) (the critic's fourth look).
    pub desktop: bool,
}

/// Move the files of a ready staging folder in `updates` into `root`, the app's own folder, when they
/// belong to the program `running` (the module docs). Each file is checked against its hash and
/// moved by a rename, all or nothing ([`move_in`]); a half-done move an earlier start left is always
/// finished or fully undone first. A release of files only (the running program's, not its own
/// version) is moved in only when no kept hold holds it (one that does is dropped, never moved in) and
/// a fresh read of its hold let it through ([`gated_fresh`]); otherwise it waits for the running app to
/// read its hold again. When all are in: after a release that changed only files, [`DATA_VERSION_NAME`]
/// names it; the version is noted for the line's "Updated to" ([`UPDATED_NAME`]); the staging folder
/// goes. Staging folders of no use any more (for another program, not newer than this one) go too, any
/// half-done move of theirs undone first.
pub fn commit(updates: &Path, root: &Path, running: &str, at: &AtStart) -> Commit {
    let running = running.trim_start_matches('v');
    let Ok(entries) = std::fs::read_dir(updates) else { return Commit::Nothing };
    let mut folders: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let version = name.strip_prefix(STAGING_PREFIX)?.to_string();
            e.path().is_dir().then_some((version, e.path()))
        })
        .collect();
    // The newest first: when two are ready for this program, the newer one's files win.
    folders.sort_by(|a, b| if super::is_newer(&a.0, &b.0) { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater });
    let mut outcome = Commit::Nothing;
    // The newest ready folder for this program decides; an older one is superseded by it, also when the
    // newest waits for a fresh read of its hold.
    let mut decided = false;
    for (version, dir) in folders {
        let ready = ready_of(&dir);
        // A move that reached its last file is finished, never undone or dropped (the critic's sixth look).
        if let Some(r) = ready.as_ref().filter(|_| moved(&dir)) {
            decided |= r.program == running;
            outcome = move_in(r, &dir, updates, root, running, at.desktop);
            continue;
        }
        match &ready {
            // For this program: the newest is moved in; an older one is superseded by it.
            Some(r) if r.program == running && !decided => {
                decided = true;
                let files_only = r.version != running;
                let outstanding = half_moved(r, &dir, root);
                if (files_only || at.desktop) && (at.held)(&r.version) {
                    log::warn!("Updater: v{} was held back by the project; its files are dropped, never moved in", r.version);
                    drop_folder(r, &dir, root);
                } else if files_only && !outstanding && !gated_fresh(&dir, &r.version, at.now) {
                    log::info!("Updater: v{}'s files wait: their hold was not read freshly enough before this start", r.version);
                } else {
                    outcome = move_in(r, &dir, updates, root, running, at.desktop);
                }
            }
            Some(r) if r.program == running => drop_folder(r, &dir, root),
            // For a program older than this one: never of use again.
            Some(r) if !super::is_newer(&r.program, running) => drop_folder(r, &dir, root),
            // Waiting for its newer program, or still arriving: kept while its release is newer than
            // this program, removed once this program is as new.
            _ if !super::is_newer(&version, running) => {
                match &ready {
                    Some(r) => drop_folder(r, &dir, root),
                    None => {
                        if let Err(e) = disk_remove_dir(&dir) {
                            log::warn!("Updater: {} could not be removed ({e})", dir.display());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    outcome
}

/// Whether an earlier start left a move of this folder half done or finished it to its last file: its
/// moved mark ([`MOVED_NAME`]), a kept copy beside a place, or a file whose staged copy is gone (only a
/// move takes a staged copy away).
fn half_moved(ready: &Ready, dir: &Path, root: &Path) -> bool {
    let base = dir.join(FILES_DIR);
    moved(dir) || ready.files.iter().filter(|f| safe_path(&f.path)).any(|f| before_of(&root.join(&f.path)).is_file() || !base.join(&f.path).is_file())
}

/// In a staging folder: written once every file of the move is in its place, BEFORE anything else of it
/// (2026-11-29, the critic's sixth look). From then on the move is never undone, only finished: a re-run
/// once undid a finished move whose folder had stayed (its removal failed) because the person had since
/// edited one moved file, and with the kept copies already gone, every other file went with the folder.
pub const MOVED_NAME: &str = "moved.json";

/// Whether the move of the staging folder `dir` reached its last file ([`MOVED_NAME`]).
fn moved(dir: &Path) -> bool {
    dir.join(MOVED_NAME).is_file()
}

/// Drop a staging folder: one whose move reached its last file only goes (its files are in, never
/// undone); otherwise any half-done move of it is undone first, and never while that undo could not
/// finish (the next start tries again). A removal that fails is logged, and the next start goes on.
fn drop_folder(ready: &Ready, dir: &Path, root: &Path) {
    if !moved(dir) {
        if let Err(e) = undo(ready, dir, root) {
            log::warn!("Updater: v{}'s half-done move could not be undone ({e}); its folder stays for the next start", ready.version);
            return;
        }
    }
    if let Err(e) = disk_remove_dir(dir) {
        log::warn!("Updater: v{}'s staging folder could not be removed ({e}); the next start goes on", ready.version);
    }
}

/// Where a file waits beside its place while a staged copy takes it ([`BEFORE_SUFFIX`]).
fn before_of(to: &Path) -> PathBuf {
    PathBuf::from(format!("{}{BEFORE_SUFFIX}", to.display()))
}

/// `path`, or the first of `path.1`, `path.2`, ... that is free: a copy kept for the person never goes
/// over one kept before.
fn free_place(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    (1..).map(|n| PathBuf::from(format!("{}.{n}", path.display()))).find(|p| !p.exists()).unwrap_or_else(|| path.to_path_buf())
}

/// Move the person's file at `from` into `keep` (a free place there), its folder made.
fn keep_aside(from: &Path, keep: &Path) -> std::io::Result<()> {
    if let Some(dir) = keep.parent() {
        std::fs::create_dir_all(dir)?;
    }
    disk_rename(from, &free_place(keep))
}

/// Copy `from` to `to` whole: beside it first, then renamed (a stop leaves no half copy).
fn copy_whole(from: &Path, to: &Path) -> std::io::Result<()> {
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = PathBuf::from(format!("{}.tmp", to.display()));
    disk_copy(from, &tmp)?;
    disk_rename(&tmp, to)
}

/// Put back a move that did not reach its last file: every file in its place whose staged copy is gone
/// and that is still the release's goes back to the staging folder, then the copy it replaced (kept
/// beside it) back to its place. A moved file the person changed since (after an earlier start died
/// part-way) stays in place, and its kept copy goes to `kept-edits/v<version>-undone/`, so a place is never
/// left empty and nothing is lost (the critic's sixth look). It stops at the first operation that
/// fails; the next start goes on from there.
fn undo(ready: &Ready, dir: &Path, root: &Path) -> Result<(), String> {
    let base = dir.join(FILES_DIR);
    let kept = root.join(KEPT_EDITS_DIR).join(format!("v{}-undone", ready.version));
    for f in ready.files.iter().rev().filter(|f| safe_path(&f.path)) {
        let (from, to) = (base.join(&f.path), root.join(&f.path));
        let before = before_of(&to);
        if !from.is_file() && holds(&to, f) {
            if let Some(parent) = from.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            disk_rename(&to, &from).map_err(|e| format!("{}: {e}", to.display()))?;
        }
        if before.is_file() {
            if to.exists() {
                keep_aside(&before, &kept.join(&f.path)).map_err(|e| format!("{}: {e}", before.display()))?;
            } else {
                disk_rename(&before, &to).map_err(|e| format!("{}: {e}", before.display()))?;
            }
        }
    }
    Ok(())
}

/// The end of the name a file waits under, beside its place, while the staged copy takes it (so a
/// move that fails part-way can put every file back, [`move_in`]).
const BEFORE_SUFFIX: &str = ".hos-before-update";

/// [`commit`]'s move of one ready staging folder, safe to stop after ANY disk operation and run again
/// (2026-11-29, the critic's sixth look; data_sync_tests.rs `every_interruption_converges` stops it after
/// each one in turn). Until every file is in its place it is ALL OR NOTHING: each file still staged is
/// checked first; then each takes its place, the file it replaces kept beside it; a rename that fails
/// puts every file back ([`undo`]) and the next start tries again. A file whose staged copy is gone was
/// moved by an earlier start, and counts as in whatever the person did to it since. Once every file is
/// in, the moved mark is written ([`MOVED_NAME`]) and the move is only ever finished from then on, by
/// steps that each look at what is already done: the person's edited copies kept, on a desktop what the
/// move changes written down before any copy moves ([`Replaced`]), the copies it replaced kept and the
/// record of the folder written ([`Held`]), on a phone the copies dropped; the staging folder goes last,
/// only once all of that is done, and a removal that fails is logged and finished at the next start.
fn move_in(ready: &Ready, dir: &Path, updates: &Path, root: &Path, running: &str, desktop: bool) -> Commit {
    let base = dir.join(FILES_DIR);
    if let Some(bad) = ready.files.iter().find(|f| !safe_path(&f.path)) {
        return Commit::Unfinished(format!("refused a path that leaves the app's folder: {}", bad.path));
    }
    if !moved(dir) {
        // Copies of this release kept before its moved mark can only be a finished put back's, left
        // when their folder's removal failed (step 3, which writes them, runs only after the mark):
        // never a re-run's to go on from.
        let stale = replaced_dir(updates, &ready.version);
        if stale.is_dir() {
            if let Err(e) = disk_remove_dir(&stale) {
                return Commit::Unfinished(format!("{} could not be removed ({e}); the next start goes on", stale.display()));
            }
        }
        // Never through a link (2026-11-29, the critic): a rig's data folder whose subfolders are
        // junctions into a checkout would have had a release's files moved into the checkout. A place
        // reached through a link (any folder on its way, or the file itself) stops the whole move before
        // anything moves, and the folder is dropped (any half-done move of it undone first).
        if let Some(bad) = ready.files.iter().find(|f| through_link(root, &f.path)) {
            let why = format!("{} is reached through a link, which an update never follows", bad.path);
            log::warn!("Updater: {why}; the files of v{} are dropped, never moved in", ready.version);
            drop_folder(ready, dir, root);
            // Said on the line too (the critic's fifth look: it was only in the log).
            note(&updates.join(UNFINISHED_NAME), &why);
            return Commit::Unfinished(why);
        }
        // 1. Every file still staged checked against its hash. One that no longer matches means the
        //    folder cannot be moved in: whatever an earlier start moved goes back first, and the folder
        //    is dropped only once that is done.
        if let Some(bad) = ready.files.iter().find(|f| {
            let from = base.join(&f.path);
            from.is_file() && !holds(&from, f)
        }) {
            let why = format!("{} no longer matches its hash", bad.path);
            return match undo(ready, dir, root) {
                Ok(()) => {
                    if let Err(e) = disk_remove_dir(dir) {
                        log::warn!("Updater: v{}'s staging folder could not be removed ({e})", ready.version);
                    }
                    Commit::Unfinished(why)
                }
                Err(e) => {
                    let why = format!("{why}; putting the earlier files back stopped at {e}");
                    note(&updates.join(UNFINISHED_NAME), &why);
                    Commit::Unfinished(why)
                }
            };
        }
        // 2. Each staged file into its place, the file it replaces kept beside it until all are in. If
        //    any rename fails, the whole move is undone, the files earlier starts moved too.
        for f in &ready.files {
            let (from, to) = (base.join(&f.path), root.join(&f.path));
            if !from.is_file() {
                continue;
            }
            if let Some(parent) = to.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let before = before_of(&to);
            let step = (if to.is_file() && !before.exists() { disk_rename(&to, &before) } else { Ok(()) }).and_then(|()| disk_rename(&from, &to));
            if let Err(e) = step {
                let mut why = format!("{}: {e}", to.display());
                if let Err(u) = undo(ready, dir, root) {
                    why = format!("{why}; putting the files back stopped at {u}, and the next start goes on");
                }
                note(&updates.join(UNFINISHED_NAME), &why);
                return Commit::Unfinished(why);
            }
        }
        // Every file is in: from here the move is finished, never undone.
        if let Err(e) = write_whole(&dir.join(MOVED_NAME), b"{}") {
            return Commit::Unfinished(format!("every file is in, but the moved mark could not be written ({e}); the next start goes on"));
        }
        note(&updates.join(UPDATED_NAME), &ready.version);
    }
    // 3. Finished, each part looking at what is already done (a re-run of this step goes on from there).
    let mut done = true;
    // The person's edited copies, kept beside the data folder (KEPT_EDITS_DIR) and named once. Taken
    // from beside the place, or from the replaced copies an earlier run kept.
    let kept_root = root.join(KEPT_EDITS_DIR).join(format!("v{}", ready.version));
    let replaced_root = replaced_dir(updates, &ready.version);
    for f in ready.files.iter().filter(|f| ready.keep_edits.contains(&f.path)) {
        let keep = kept_root.join(&f.path);
        if keep.is_file() {
            continue;
        }
        let source = [before_of(&root.join(&f.path)), replaced_root.join(FILES_DIR).join(&f.path)].into_iter().find(|p| p.is_file());
        if let Some(source) = source {
            if let Err(e) = copy_whole(&source, &keep) {
                log::warn!("Updater: the person's copy of {} could not be kept ({e}); the next start tries again", f.path);
                done = false;
            }
        }
    }
    if desktop {
        // What this move changes, written down before any copy moves, and read back by a re-run, never
        // worked out again from a folder half changed (the critic's fifth look). Only OTHER releases'
        // copies are dropped.
        drop_replaced_except(updates, &ready.version);
        let mut record = replaced_of(updates, &ready.version).unwrap_or_else(|| Replaced { version: ready.version.clone(), held_before: held_of(updates), ..Default::default() });
        let before_record = record.clone();
        for f in &ready.files {
            let has_copy = before_of(&root.join(&f.path)).is_file() || replaced_root.join(FILES_DIR).join(&f.path).is_file();
            if has_copy && !record.replaced.contains(&f.path) {
                record.added.retain(|p| *p != f.path);
                record.replaced.push(f.path.clone());
            } else if !has_copy && !record.replaced.contains(&f.path) && !record.added.contains(&f.path) {
                record.added.push(f.path.clone());
            }
            record.wrote.insert(f.path.clone(), f.sha256.to_ascii_lowercase());
        }
        if record != before_record || !replaced_root.join(REPLACED_NAME).is_file() {
            let noted = std::fs::create_dir_all(replaced_root.join(FILES_DIR)).map_err(|e| e.to_string()).and_then(|()| write_whole(&replaced_root.join(REPLACED_NAME), &serde_json::to_vec_pretty(&record).unwrap_or_default()));
            if let Err(e) = noted {
                log::warn!("Updater: what v{}'s move replaced could not be noted ({e}); the next start goes on", ready.version);
                return Commit::Moved { version: ready.version.clone(), files: ready.files.len() };
            }
        }
        for f in &ready.files {
            let before = before_of(&root.join(&f.path));
            if !before.is_file() {
                continue;
            }
            let copy = replaced_root.join(FILES_DIR).join(&f.path);
            let kept_copy = copy.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| disk_rename(&before, &copy));
            if let Err(e) = kept_copy {
                log::warn!("Updater: the copy {} replaced could not be kept yet ({e}); the next start goes on", f.path);
                done = false;
            }
        }
        // The record of the folder: as it was before this move (never the half-written one an earlier
        // run left), with what this move wrote. A folder with no record yet counts as the running
        // program's release (desktop.rs writes one at every start, so this is a folder whose updates
        // folder was cleared).
        let mut held = record.held_before.clone().unwrap_or(Held { base: Some(running.to_string()), ..Default::default() });
        for f in &ready.files {
            held.files.insert(f.path.clone(), f.sha256.to_ascii_lowercase());
        }
        if held_of(updates).as_ref() != Some(&held) {
            if let Err(e) = write_held(updates, &held) {
                log::warn!("Updater: what the folder holds after v{} could not be noted ({e}); the next start goes on", ready.version);
                done = false;
            }
        }
    } else {
        // A phone keeps no copies (also those an earlier start that died left).
        for f in &ready.files {
            let before = before_of(&root.join(&f.path));
            if before.is_file() {
                if let Err(e) = disk_remove(&before) {
                    log::warn!("Updater: {} could not be removed yet ({e}); the next start goes on", before.display());
                    done = false;
                }
            }
        }
    }
    // Said once: how many of the person's copies this move keeps (every run's, not only this one's).
    let kept = ready.keep_edits.iter().filter(|p| kept_root.join(p.as_str()).is_file()).count();
    if kept > 0 && !updates.join(KEPT_NAME).is_file() && done {
        note(&updates.join(KEPT_NAME), &format!("{kept}\n{}", kept_root.display()));
    }
    if ready.version != running {
        let v = DataVersion { data: ready.version.clone(), program: running.to_string() };
        if let Err(e) = write_whole(&updates.join(DATA_VERSION_NAME), &serde_json::to_vec(&v).unwrap_or_default()) {
            log::warn!("Updater: could not note the files' release {}: {e}", ready.version);
            done = false;
        }
    }
    // 4. The staging folder goes last, only once all of the above is done; a removal that fails is said
    //    in the log (the critic's sixth look: it was silent), and the next start finishes it.
    if done {
        if let Err(e) = disk_remove_dir(dir) {
            log::warn!("Updater: v{}'s staging folder could not be removed ({e}); the next start finishes the move", ready.version);
        }
    }
    Commit::Moved { version: ready.version.clone(), files: ready.files.len() }
}

/// Write a note for the line (best kept; a note that could not be written is logged).
fn note(path: &Path, text: &str) {
    if let Err(e) = disk_write(path, text) {
        log::warn!("Updater: the note {} could not be written ({e})", path.display());
    }
}

/// Remove the replaced-copies folders a desktop kept for releases other than `version` (its move
/// replaces them; its own folder is a re-run's, kept).
fn drop_replaced_except(updates: &Path, version: &str) {
    let own = replaced_dir(updates, version);
    let Ok(entries) = std::fs::read_dir(updates) else { return };
    for e in entries.flatten() {
        if e.file_name().to_string_lossy().starts_with(REPLACED_PREFIX) && e.path().is_dir() && e.path() != own {
            if let Err(err) = disk_remove_dir(&e.path()) {
                log::warn!("Updater: {} could not be removed ({err})", e.path().display());
            }
        }
    }
}

/// In the updates folder: why a start could not move every file of an update in (it put them all
/// back), for the line to say once ([`take_unfinished`]).
pub const UNFINISHED_NAME: &str = "data-unfinished.txt";

/// At start: why the move of an update's files was put back, when it was (said once by the line).
pub fn take_unfinished(updates: &Path) -> Option<String> {
    let path = updates.join(UNFINISHED_NAME);
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    Some(text.trim().to_string())
}

/// At start: how many of the person's edited files the last move kept, and the folder they are in
/// (said once by the line).
pub fn take_kept(updates: &Path) -> Option<(usize, String)> {
    let path = updates.join(KEPT_NAME);
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    let (count, folder) = text.split_once('\n')?;
    Some((count.trim().parse().ok()?, folder.trim().to_string()))
}

/// Whether the place of `rel` under `root` is reached through a link: `root` itself, a folder on the way,
/// or the file itself (a junction counts: on Windows `is_symlink` is true for every name-surrogate
/// reparse point).
pub fn through_link(root: &Path, rel: &str) -> bool {
    let is_link = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink());
    if is_link(root) {
        return true;
    }
    let mut at = root.to_path_buf();
    for part in rel.split('/') {
        at.push(part);
        if is_link(&at) {
            return true;
        }
    }
    false
}

/// At start: the release a start's move just brought in, said once by the line ("Updated to").
pub fn take_updated(updates: &Path) -> Option<String> {
    let path = updates.join(UPDATED_NAME);
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    let v = text.trim().trim_start_matches('v').to_string();
    (!v.is_empty()).then_some(v)
}

/// Remove the staging folders of releases older than `tag` from the updates folder, before `tag`'s
/// files are staged (2026-11-29, the critic): `tag`'s plan was made against the app's folder as it is
/// now, so an older release's files still waiting (a release of files only, say, staged and not yet
/// moved in) are superseded; moved in later, they would put back content `tag` changed back. A folder
/// whose move has begun (its moved mark, or a staged copy gone) is never removed here: only a start
/// finishes or undoes it (the critic's sixth look: removed here, a move cut off half done would have left
/// copies beside their places and a record that no longer matched the folder).
pub fn drop_older_staging(updates: &Path, tag: &str) {
    let Ok(entries) = std::fs::read_dir(updates) else { return };
    for e in entries.flatten() {
        let Ok(name) = e.file_name().into_string() else { continue };
        let Some(v) = name.strip_prefix(STAGING_PREFIX) else { continue };
        let dir = e.path();
        if !super::is_newer(tag.trim_start_matches('v'), v) || !dir.is_dir() {
            continue;
        }
        let begun = moved(&dir) || ready_of(&dir).is_some_and(|r| r.files.iter().any(|f| safe_path(&f.path) && !dir.join(FILES_DIR).join(&f.path).is_file()));
        if begun {
            log::info!("Updater: v{v}'s move has begun; its folder stays for a start to finish");
            continue;
        }
        log::info!("Updater: dropped the files of v{v} still waiting: {tag} supersedes them");
        if let Err(err) = disk_remove_dir(&dir) {
            log::warn!("Updater: {} could not be removed ({err})", dir.display());
        }
    }
}

/// The update APK's part of a plan: where it is, and the size and SHA-256 the signed manifest names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApkPart {
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

/// A smaller update, planned ([`make_plan`]): the files to fetch, then the update APK (none when the
/// release's program is the one running: a release of files only), and the program version the
/// files are for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub files: Vec<DataFile>,
    pub file_bytes: u64,
    pub apk: Option<ApkPart>,
    pub program: String,
}

impl Plan {
    /// Every byte the update downloads: the files and the update APK.
    pub fn bytes(&self) -> u64 {
        self.file_bytes + self.apk.as_ref().map_or(0, |a| a.size)
    }
}

/// What planning a smaller update needs: the release, what its signed manifest vouches for, where
/// its files are, and the running version's own signed manifest (to compare programs).
#[derive(Debug, Clone)]
pub struct PlanJob {
    /// The release's tag (`v0.1580.0`).
    pub tag: String,
    /// The version running (`0.1579.0`).
    pub running: String,
    /// The release's signed manifest's word on the extras ([`super::phone::Signed`]).
    pub signed: super::phone::Signed,
    /// The data manifest's address on the release, and the update APK's.
    pub data_manifest_url: Option<String>,
    pub update_apk_url: Option<String>,
    /// The running version's signed manifest and signature addresses.
    pub own_manifest_url: Option<String>,
    pub own_sig_url: Option<String>,
    /// The app's own folder (the files' places) and whether to skip the 3D world's files.
    pub root: PathBuf,
    pub skip_world: bool,
    /// The release keys to check the running version's manifest with (the compiled-in ones; a test's
    /// own).
    pub keys: humanity_protocol::release_signature::SigningPubkeys,
    /// The whole APK's size: a smaller update that would download nearly as much is not one.
    pub whole_apk_size: u64,
}

/// The program fingerprint the running version's own signed manifest carries, when it can be read
/// and checks out (both signatures, its version the running one).
fn own_program(job: &PlanJob) -> Option<String> {
    let manifest = super::http_get_bytes(job.own_manifest_url.as_deref()?).ok()?;
    let sig = super::http_get_bytes(job.own_sig_url.as_deref()?).ok()?;
    let sig: humanity_protocol::release_signature::ManifestSignature = serde_json::from_slice(&sig).ok()?;
    humanity_protocol::release_signature::verify_manifest_bytes_with(&manifest, &sig, &job.keys).ok()?;
    let m: humanity_protocol::release_signature::ReleaseManifest = serde_json::from_slice(&manifest).ok()?;
    (m.version.trim_start_matches('v') == job.running.trim_start_matches('v')).then_some(m.program).flatten()
}

/// Fetch at most [`MANIFEST_MAX_BYTES`] of `url`.
pub(crate) fn get_capped(url: &str) -> Result<Vec<u8>, String> {
    let resp = fetch::agent().get(url).set("User-Agent", "HumanityOS-Updater").call().map_err(|e| format!("{url}: {e}"))?;
    let mut buf = Vec::new();
    resp.into_reader().take(MANIFEST_MAX_BYTES + 1).read_to_end(&mut buf).map_err(|e| format!("{url}: {e}"))?;
    if buf.len() as u64 > MANIFEST_MAX_BYTES {
        return Err(format!("{url} is larger than {MANIFEST_MAX_BYTES} bytes"));
    }
    Ok(buf)
}

/// Plan the smaller update of a release (on a thread: a data manifest of about a megabyte, and every
/// file the app holds hashed, about 150 MB on a phone). `Ok(None)`: the release offers no smaller
/// update (its signed manifest does not list the data manifest and the update APK, or the release does
/// not carry them), so the whole APK is downloaded, as before. `Err`: the data manifest could not be
/// read or is not the one the signed manifest names; the whole APK then too.
pub fn make_plan(job: &PlanJob) -> Result<Option<Plan>, String> {
    let (Some((_, dm_sha, _)), Some((apk_sha, apk_size))) = (&job.signed.data_manifest, &job.signed.update_apk) else { return Ok(None) };
    let (Some(dm_url), Some(apk_url)) = (&job.data_manifest_url, &job.update_apk_url) else { return Ok(None) };
    // A release of files only: its program is the running version's, by both signed manifests.
    let files_only = job.signed.program.is_some() && own_program(job) == job.signed.program;
    let manifest = parse_manifest(&get_capped(dm_url)?, dm_sha, &job.tag)?;
    let wanted = plan(&manifest, &job.root, job.skip_world);
    // Not worth it when it is nearly the whole APK anyway, or thousands of requests (the critic,
    // 2026-11-29): a program release whose changed files and update APK come to most of the whole
    // APK, or that changes more than MAX_FILES files, downloads the whole APK (one file, from the
    // release-asset host). A release of files only keeps its files: the whole APK would mean an install.
    let update_size = *apk_size;
    if !files_only && job.whole_apk_size > 0 && (wanted.files.len() > MAX_FILES || (wanted.bytes + update_size) * 10 >= job.whole_apk_size * 8) {
        log::info!("Updater: {}'s smaller update would be {} files, {} bytes, against a whole APK of {}: the whole APK it is", job.tag, wanted.files.len(), wanted.bytes + update_size, job.whole_apk_size);
        return Ok(None);
    }
    let running = job.running.trim_start_matches('v').to_string();
    Ok(Some(Plan {
        files: wanted.files,
        file_bytes: wanted.bytes,
        apk: (!files_only).then(|| ApkPart { url: apk_url.clone(), sha256: apk_sha.clone(), size: *apk_size }),
        program: if files_only { running } else { job.tag.trim_start_matches('v').to_string() },
    }))
}

/// Download a planned smaller update into the updates folder `updates` (on the download thread): the
/// files into the release's staging folder ([`stage`]), then the update APK beside the others as
/// `HumanityOS-<version>.update.apk` (super::phone::update_file_name), continued where it stopped and
/// checked against the signed manifest's hash (a continued one that does not match fetched whole once).
/// `progress` is told the share done of everything and answers whether to go on.
pub fn download(plan: &Plan, tag: &str, updates: &Path, progress: &mut dyn FnMut(f32) -> bool) -> Result<(), super::phone::Refusal> {
    download_with(plan, tag, updates, &[SOURCE], progress)
}

/// [`download`] with the files fetched from `sources` (a test's loopback server; the project's own
/// servers, the next approved improvement).
pub fn download_with(plan: &Plan, tag: &str, updates: &Path, sources: &[&str], progress: &mut dyn FnMut(f32) -> bool) -> Result<(), super::phone::Refusal> {
    use super::phone::Refusal;
    let total = plan.bytes().max(1) as f64;
    let staging = staging_dir(updates, tag);
    drop_older_staging(updates, tag);
    let mut files_progress = |done: u64| progress((done as f64 / total) as f32);
    match stage(tag, &plan.program, &plan.files, &staging, sources, &mut files_progress) {
        Ok(()) => {}
        Err(StageError::Stopped) => return Err(Refusal::OnMobileData),
        Err(StageError::Failed(e)) => return Err(Refusal::Download(e)),
        Err(StageError::Mismatch { path, expected, got }) => {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(Refusal::FileMismatch(format!("{path}: listed {expected}, got {got}")));
        }
    }
    let Some(apk) = &plan.apk else { return Ok(()) };
    let name = super::phone::update_file_name(tag);
    let (done, part) = (updates.join(&name), updates.join(format!("{name}.part")));
    let base = plan.file_bytes as f64;
    let mut apk_progress = |share: f32| progress(((base + share.clamp(0.0, 1.0) as f64 * apk.size as f64) / total) as f32);
    let mut whole_again = false;
    loop {
        let fetched = fetch::to_part(&apk.url, &part, apk.size, &mut apk_progress).map_err(|e| if e == fetch::STOPPED { Refusal::OnMobileData } else { Refusal::Download(e) })?;
        if fetched.sha256.eq_ignore_ascii_case(&apk.sha256) {
            return std::fs::rename(&part, &done).map_err(|e| Refusal::Download(format!("{}: {e}", done.display())));
        }
        let _ = std::fs::remove_file(&part);
        if fetched.resumed && !whole_again {
            whole_again = true;
            continue;
        }
        // Part of the smaller update, so refused as one of its files: Try again then takes the whole
        // APK, which is checked on its own (Updater: `smaller_refused`).
        return Err(Refusal::FileMismatch(format!("{UPDATE_APK_NAME}: the signed release manifest names {}, got {}", apk.sha256, fetched.sha256)));
    }
}

/// At a phone's start, before anything reads the app's files (src/android.rs): move in the files of
/// the release this program belongs to, or of a release that changed only files, when they are ready
/// ([`commit`]), and say what happened in the log.
pub fn commit_at_start(root: &Path) {
    let Some(updates) = super::phone::folder() else { return };
    // The holds this app has read and kept (config.json `update_holds`): a release of files only one of
    // them holds is never moved in.
    let holds = crate::config::AppConfig::load().update_holds;
    let held = |v: &str| super::hold::held(&holds, v).is_some();
    match commit(&updates, root, env!("CARGO_PKG_VERSION"), &AtStart { held: &held, now: now_secs(), desktop: false }) {
        Commit::Nothing => {}
        Commit::Moved { version, files } => log::info!("Updater: moved {files} files of v{version} into place"),
        Commit::Unfinished(why) => log::warn!("Updater: the files of the update were not all moved in ({why}); the next start goes on"),
    }
}

#[cfg(test)]
#[path = "data_sync_tests.rs"]
mod tests;
