//! The desktop's update (2026-11-29; docs/design/platforms.md "The rest of the approved list", BUG-430).
//!
//! - **The files that changed come with the program.** Before, a desktop's update replaced only its
//!   exe, so a release's assets and the data files not compiled in never reached an installed desktop.
//!   Now the release's signed data manifest is read (the release's signed manifest names its SHA-256)
//!   and compared with the running release's own (its signed manifest names that one's), and the files
//!   that changed between the two, or are new, are fetched and checked into
//!   `updates/data-<version>/files/` beside the data folder ([`sync`]), BEFORE the exe is downloaded.
//!   They take their places at the next start, before anything reads them ([`commit_at_start`],
//!   data_sync.rs `commit`: all or nothing, as on the phone, never through a link).
//! - **A person's edits stay** (the critic's third look, 2026-11-29). A file that did not change
//!   between the releases is never touched. A file that changed AND that the person edited (it is
//!   neither release's) gets the new version, and the person's copy is kept in `kept-edits/v<version>/`
//!   beside the data folder; the line says so once. Without the running release's manifest nothing is
//!   overwritten blind: the files wait for an update whose manifest can be read.
//! - **Never blocks the program** (the same look). The files come one by one from GitHub's raw file
//!   host; when that host cannot serve them (a filter), or a release changes more than
//!   data_sync's `MAX_FILES`, they come from the release's data archive instead (`HumanityOS-data-
//!   <tag>.tar.gz`, from GitHub's release host, then the project's own server), each file checked
//!   against the signed data manifest as it is unpacked. When neither can, the program updates
//!   anyway (its security fixes never wait on its page files) and the line says its files stay as they
//!   were. A file that does not match its signed hash refuses the whole release, for good.
//! - **Install by itself, at a safe moment.** The default on the desktop too (the operator, 2026-11-28:
//!   "I feel like auto-update should be default on to protect users."): a version found is downloaded,
//!   checked and put in place by itself (`Updater::settle_desktop`), and starts the next time
//!   HumanityOS opens; the app never restarts by itself. A developer's build, and a build a script
//!   started to check it (a rig, `just launch-bg`), never updates by itself ([`dev_build`]).
//! - **A hold read after the swap still wins** (the same look). The exe the swap replaced is kept as
//!   [`old_exe`] until a hold read of the new version comes back clear; a hold that arrives first puts
//!   it back ([`undo_swap`], or [`roll_back`] when the held version already runs), and the held
//!   version's files are never moved in.

use std::io::Read;
use std::path::{Path, PathBuf};

use super::data_sync::{self, DataFile, DataManifest, Wanted};
use super::{fetch, http_get_bytes};

/// A build that never updates by itself ([`never_by_itself`] for this process). Download on the line
/// still works.
pub fn dev_build() -> bool {
    let exe_in_tree = humanity_core::storage::exe_dir().ancestors().any(|dir| dir.join("Cargo.toml").is_file());
    let no_handoff = std::env::var(crate::release_update::NO_HANDOFF_ENV).ok();
    never_by_itself(exe_in_tree, no_handoff.as_deref(), super::desktop_updates_folder().is_some())
}

/// Whether a build never updates by itself: its exe is under a source tree (a folder above it holds
/// Cargo.toml: the `target` folder of a checkout); its data folder is not its own to change (a source
/// tree's, or reached through a link: `own_folder` false); or a script started it to check that very
/// exe, a rig or `just launch-bg`, which set `HUMANITY_NO_HANDOFF` (`no_handoff`, release_update.rs
/// `NO_HANDOFF_ENV`; scripts/tests/rig-boot.test.js holds every script that boots the game to it). Such
/// a boot runs exactly the exe it checked, so it never swaps in a release by itself either (2026-11-29,
/// the critic's third look: a rig's folder whose subfolders are junctions into the checkout could
/// otherwise have updated itself into the checkout). The rigs' variable rather than a new one: they
/// all set it already, for the same reason.
pub fn never_by_itself(exe_in_tree: bool, no_handoff: Option<&str>, own_folder: bool) -> bool {
    exe_in_tree || crate::release_update::handoff_block_reason(no_handoff, false).is_some() || !own_folder
}

/// Whether the file at `path` is already `f`: the same size, then the same SHA-256.
fn holds(path: &Path, f: &DataFile) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == f.size) && data_sync::file_sha256(path).is_some_and(|h| h.eq_ignore_ascii_case(&f.sha256))
}

/// The desktop's files to fetch, and which of them replace the person's own edit (the module docs):
/// the 3D world's included, the compiled-in ones left to the program's own refresh. A file is taken
/// when it changed between the running release (`own`) and the new one, or is new in it, and the folder
/// `root` does not already hold it as the new release lists it; a changed file the folder does not hold
/// at all is not filled in. A taken file the folder holds as neither release lists it is the person's
/// edit: its copy is kept when the new one moves in.
pub fn plan(manifest: &DataManifest, own: &DataManifest, root: &Path) -> (Wanted, Vec<String>) {
    let mut wanted = Wanted::default();
    let mut keep = Vec::new();
    for f in &manifest.files {
        if f.compiled_in || !data_sync::safe_path(&f.path) {
            continue;
        }
        let before = own.files.iter().find(|g| g.path == f.path);
        let at = root.join(&f.path);
        let take = match before {
            // Unchanged between the releases: never touched (a person's edit stays).
            Some(g) if g.sha256.eq_ignore_ascii_case(&f.sha256) => false,
            // Changed: where the folder holds it.
            Some(_) => at.is_file(),
            // New in this release.
            None => true,
        };
        if !take || holds(&at, f) {
            continue;
        }
        if let Some(g) = before {
            // Neither the running release's copy nor the new one: the person's own edit.
            if at.is_file() && !holds(&at, g) {
                keep.push(f.path.clone());
            }
        }
        wanted.bytes += f.size;
        wanted.files.push(f.clone());
    }
    (wanted, keep)
}

/// What syncing a release's files needs on the download's thread ([`sync`]).
#[derive(Debug, Clone)]
pub struct Job {
    /// The release's tag (`v0.1600.8`) and the version running (`0.1600.7`).
    pub tag: String,
    pub running: String,
    /// The release's data manifest on the release, and the running release's signed manifest, its
    /// signature and its data manifest (to know what changed between the two).
    pub data_manifest_url: Option<String>,
    pub own_manifest_url: String,
    pub own_sig_url: String,
    pub own_data_manifest_url: String,
    /// The release's data archive: its addresses (GitHub's release host, then the project's servers)
    /// and its size from the release's asset list (never more is read).
    pub archive_urls: Vec<String>,
    pub archive_size: u64,
    /// The folder above the data folder (the files' places) and the updates folder beside it.
    pub root: PathBuf,
    pub updates: PathBuf,
    /// Where the files are fetched one by one (data_sync.rs `SOURCE`; a test's server).
    pub sources: Vec<String>,
    /// The release keys the running release's manifest is checked with (the compiled-in ones).
    pub keys: humanity_protocol::release_signature::SigningPubkeys,
}

/// What a sync came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Synced {
    /// The files are staged for the release's program (how many, and how many replace an edit).
    Staged { files: usize, kept: usize },
    /// Nothing staged, and the program updates anyway: why (said small on the line, logged).
    Skipped(String),
}

/// Why a sync refused the release: a file, or its data manifest, is not the one its signed record
/// names (after one whole fetch). For good: nothing of the release is installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused(pub String);

/// The data manifest `name` names in a signed release manifest (already checked): its SHA-256.
fn listed_sha(manifest: &humanity_protocol::release_signature::ReleaseManifest, name: &str) -> Option<String> {
    manifest.artifacts.iter().find(|a| a.name == name).map(|a| a.sha256.to_ascii_lowercase())
}

/// The running release's data manifest, when its signed manifest can be read, checks out (both
/// signatures, its version the running one) and lists it, and the file matches.
fn own_manifest(job: &Job) -> Result<DataManifest, String> {
    let manifest = http_get_bytes(&job.own_manifest_url)?;
    let sig = http_get_bytes(&job.own_sig_url)?;
    let sig: humanity_protocol::release_signature::ManifestSignature = serde_json::from_slice(&sig).map_err(|e| format!("its signature does not read: {e}"))?;
    humanity_protocol::release_signature::verify_manifest_bytes_with(&manifest, &sig, &job.keys)?;
    let m: humanity_protocol::release_signature::ReleaseManifest = serde_json::from_slice(&manifest).map_err(|e| format!("it does not read: {e}"))?;
    let running = job.running.trim_start_matches('v');
    if m.version.trim_start_matches('v') != running {
        return Err(format!("it is of {}, not {running}", m.version));
    }
    let sha = listed_sha(&m, &format!("data-manifest-v{running}.json")).ok_or("it lists no data manifest")?;
    data_sync::parse_manifest(&data_sync::get_capped(&job.own_data_manifest_url)?, &sha, running)
}

/// Fetch and check the files of the release `job` names that this desktop needs ([`plan`]) into its
/// staging folder, marked ready for the release's program, so the next start moves them in. `signed`
/// is the release's signed manifest, already checked. One by one from the raw file host, else from the
/// release's data archive ([`stage_from_archive`]); when neither can, [`Synced::Skipped`] and the program
/// updates anyway. `progress` is told the share done and answers whether to go on.
pub fn sync(job: &Job, signed: &humanity_protocol::release_signature::ReleaseManifest, progress: &mut dyn FnMut(f32) -> bool) -> Result<Synced, Refused> {
    let version = job.tag.trim_start_matches('v');
    let name = format!("data-manifest-v{version}.json");
    let (Some(sha), Some(url)) = (listed_sha(signed, &name), job.data_manifest_url.as_deref()) else {
        return Ok(Synced::Skipped(format!("{} lists no data manifest", job.tag)));
    };
    let bytes = match data_sync::get_capped(url) {
        Ok(b) => b,
        Err(e) => return Ok(Synced::Skipped(format!("its data manifest could not be fetched ({e})"))),
    };
    let manifest = data_sync::parse_manifest(&bytes, &sha, version).map_err(Refused)?;
    // Without the running release's manifest an edit cannot be told from an old file: nothing is
    // overwritten blind; the files wait for an update whose manifest can be read.
    let own = match own_manifest(job) {
        Ok(own) => own,
        Err(e) => return Ok(Synced::Skipped(format!("the running release's data manifest could not be read ({e}), so no file is replaced blind"))),
    };
    let (wanted, keep) = plan(&manifest, &own, &job.root);
    log::info!("Updater: {} brings {} changed files ({} bytes) to this desktop, {} of them over the person's own edit", job.tag, wanted.files.len(), wanted.bytes, keep.len());
    let staging = data_sync::staging_dir(&job.updates, &job.tag);
    data_sync::drop_older_staging(&job.updates, &job.tag);
    let total = wanted.bytes.max(1) as f64;
    let staged = Synced::Staged { files: wanted.files.len(), kept: keep.len() };
    // Thousands of single files: the archive is the better download (data_sync.rs MAX_FILES).
    if wanted.files.len() <= data_sync::MAX_FILES {
        let sources: Vec<&str> = job.sources.iter().map(String::as_str).collect();
        match data_sync::stage_keeping(&job.tag, &job.tag, &wanted.files, &keep, &staging, &sources, &mut |done| progress((done as f64 / total) as f32)) {
            Ok(()) => return Ok(staged),
            // The bad file alone goes (stage deleted it); the rest stays staged. For good.
            Err(data_sync::StageError::Mismatch { path, expected, got }) => return Err(Refused(format!("{path}: the signed record names {expected}, the file is {got}"))),
            Err(data_sync::StageError::Stopped) => return Ok(Synced::Skipped(fetch::STOPPED.to_string())),
            Err(data_sync::StageError::Failed(e)) => log::warn!("Updater: the files of {} could not be fetched one by one ({e}); the release's data archive instead", job.tag),
        }
    } else {
        log::info!("Updater: {} changes {} files, more than {}: the release's data archive instead", job.tag, wanted.files.len(), data_sync::MAX_FILES);
    }
    match stage_from_archive(job, &wanted.files, &keep, &staging, progress) {
        Ok(()) => Ok(staged),
        Err(ArchiveError::Mismatch(why)) => Err(Refused(why)),
        Err(ArchiveError::Failed(why)) => Ok(Synced::Skipped(format!("its files could not be fetched, one by one or from its data archive ({why})"))),
    }
}

/// Why reading the data archive stopped.
#[derive(Debug)]
enum ArchiveError {
    /// A file in it is not the one the signed data manifest names: for good.
    Mismatch(String),
    /// The network, the archive's shape, or the disk.
    Failed(String),
}

/// Stage `files` from the release's data archive (`job.archive_urls` in order, at most
/// `job.archive_size` bytes read), each file written beside its place in the staging folder while its
/// SHA-256 is worked out, kept only when it is the one the signed data manifest names; the other files
/// in the archive are read past. Then the ready mark (data_sync.rs `stage_keeping`, which finds every
/// file already staged).
fn stage_from_archive(job: &Job, files: &[DataFile], keep: &[String], staging: &Path, progress: &mut dyn FnMut(f32) -> bool) -> Result<(), ArchiveError> {
    let mut last = String::from("the release carries no data archive");
    for url in &job.archive_urls {
        match read_archive(url, job.archive_size, files, staging, progress) {
            Ok(()) => {
                return data_sync::stage_keeping(&job.tag, &job.tag, files, keep, staging, &[], &mut |_| true).map_err(|e| ArchiveError::Failed(format!("{e:?}")));
            }
            Err(ArchiveError::Mismatch(why)) => return Err(ArchiveError::Mismatch(why)),
            Err(ArchiveError::Failed(e)) => {
                log::warn!("Updater: the data archive at {url} could not be read ({e})");
                last = e;
            }
        }
    }
    Err(ArchiveError::Failed(last))
}

/// One address's data archive, gzip then tar, read once from start to end ([`stage_from_archive`]).
fn read_archive(url: &str, size: u64, files: &[DataFile], staging: &Path, progress: &mut dyn FnMut(f32) -> bool) -> Result<(), ArchiveError> {
    let failed = |e: String| ArchiveError::Failed(e);
    let response = fetch::agent().get(url).set("User-Agent", "HumanityOS-Updater").call().map_err(|e| failed(format!("{url}: {e}")))?;
    let cap = if size > 0 { size } else { u64::MAX };
    let mut gz = flate2::read::GzDecoder::new(response.into_reader().take(cap));
    let mut left: std::collections::HashMap<&str, &DataFile> = files.iter().map(|f| (f.path.as_str(), f)).collect();
    let total = files.len().max(1) as f32;
    let base = staging.join(data_sync::FILES_DIR);
    for_each_entry(&mut gz, &mut |name, len, reader| {
        let Some(f) = left.remove(name) else {
            return std::io::copy(&mut reader.take(len), &mut std::io::sink()).map(|_| true).map_err(|e| failed(format!("{url}: {e}")));
        };
        if len != f.size {
            return Err(ArchiveError::Mismatch(format!("{}: the archive holds {len} bytes, the signed record names {}", f.path, f.size)));
        }
        let dest = base.join(&f.path);
        if let Some(dir) = dest.parent() {
            std::fs::create_dir_all(dir).map_err(|e| failed(format!("{}: {e}", dir.display())))?;
        }
        let part = PathBuf::from(format!("{}.part", dest.display()));
        let sha = write_hashed(&mut reader.take(len), &part).map_err(|e| failed(format!("{}: {e}", part.display())))?;
        if !sha.eq_ignore_ascii_case(&f.sha256) {
            let _ = std::fs::remove_file(&part);
            return Err(ArchiveError::Mismatch(format!("{}: the signed record names {}, the archive's copy is {sha}", f.path, f.sha256)));
        }
        std::fs::rename(&part, &dest).map_err(|e| failed(format!("{}: {e}", dest.display())))?;
        let done = files.len() - left.len();
        if !progress(done as f32 / total) {
            return Err(failed(fetch::STOPPED.to_string()));
        }
        Ok(!left.is_empty())
    })?;
    if let Some(missing) = left.keys().next() {
        return Err(ArchiveError::Mismatch(format!("{missing}: the signed record lists it, the release's data archive does not hold it")));
    }
    Ok(())
}

/// Copy `reader` into `path`, answering the SHA-256 of what was written.
fn write_hashed(reader: &mut impl Read, path: &Path) -> std::io::Result<String> {
    use sha2::Digest;
    use std::io::Write;
    let mut file = std::fs::File::create(path)?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        file.write_all(&buf[..n])?;
    }
    Ok(hex::encode(hasher.finalize()))
}

const BLOCK: u64 = 512;

/// Walk a tar stream (GNU tar's, as `tar czf` writes the release's data archive): `entry(name, len,
/// reader)` for each regular file, which must read exactly `len` bytes and answers whether to go on.
/// GNU long names (`L`) and pax headers (`x`, a `path=` record) name the entry after them; folders and
/// global pax headers are read past; links and every other kind are refused (an update never writes
/// one). The end is two zero blocks, or the end of the stream.
fn for_each_entry<R: Read>(reader: &mut R, entry: &mut dyn FnMut(&str, u64, &mut dyn Read) -> Result<bool, ArchiveError>) -> Result<(), ArchiveError> {
    let failed = |e: String| ArchiveError::Failed(e);
    let mut header = [0u8; BLOCK as usize];
    let mut long_name: Option<String> = None;
    loop {
        match read_block(reader, &mut header) {
            Ok(true) => {}
            Ok(false) => return Ok(()),
            Err(e) => return Err(failed(format!("the archive ends early: {e}"))),
        }
        if header.iter().all(|&b| b == 0) {
            return Ok(());
        }
        let stored: u64 = octal(&header[148..156]).map_err(failed)?;
        let sum: u64 = header.iter().enumerate().map(|(i, &b)| if (148..156).contains(&i) { b' ' as u64 } else { b as u64 }).sum();
        if sum != stored {
            return Err(failed("an archive header fails its checksum".into()));
        }
        let len = octal(&header[124..136]).map_err(failed)?;
        let padded = len.div_ceil(BLOCK) * BLOCK;
        let mut name = field(&header[0..100]);
        if &header[257..262] == b"ustar" {
            let prefix = field(&header[345..500]);
            if !prefix.is_empty() {
                name = format!("{prefix}/{name}");
            }
        }
        if let Some(long) = long_name.take() {
            name = long;
        }
        match header[156] {
            b'0' | 0 => {
                let mut body = (&mut *reader).take(padded);
                let go_on = entry(name.trim_start_matches("./"), len, &mut body)?;
                std::io::copy(&mut body, &mut std::io::sink()).map_err(|e| failed(format!("the archive ends early: {e}")))?;
                if !go_on {
                    return Ok(());
                }
            }
            // GNU long name, or a pax header naming the next entry's path.
            kind @ (b'L' | b'x') => {
                let mut text = Vec::new();
                (&mut *reader).take(padded).read_to_end(&mut text).map_err(|e| failed(format!("the archive ends early: {e}")))?;
                text.truncate(len as usize);
                long_name = if kind == b'L' { Some(field(&text)) } else { pax_path(&text) };
            }
            b'5' | b'g' => {
                std::io::copy(&mut (&mut *reader).take(padded), &mut std::io::sink()).map_err(|e| failed(format!("the archive ends early: {e}")))?;
            }
            other => return Err(failed(format!("the archive holds an entry of a kind an update never writes ({:?}): {name}", other as char))),
        }
    }
}

/// Fill `block` from `reader`: true when it was filled, false at a clean end of the stream.
fn read_block<R: Read>(reader: &mut R, block: &mut [u8]) -> std::io::Result<bool> {
    let mut got = 0;
    while got < block.len() {
        let n = reader.read(&mut block[got..])?;
        if n == 0 {
            return if got == 0 { Ok(false) } else { Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "a header cut short")) };
        }
        got += n;
    }
    Ok(true)
}

fn field(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).trim_end_matches('/').to_string()
}

fn octal(b: &[u8]) -> Result<u64, String> {
    let s = field(b);
    let s = s.trim();
    if s.is_empty() {
        return Ok(0);
    }
    u64::from_str_radix(s, 8).map_err(|_| format!("an archive header holds a bad number: {s:?}"))
}

/// The `path=` record of a pax header, when it has one.
fn pax_path(text: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(text);
    text.lines().find_map(|line| line.split_once(' ').and_then(|(_, rec)| rec.strip_prefix("path=")).map(str::to_string))
}

/// Where the exe a swap replaced is kept (`HumanityOS.exe.old` on Windows, `<name>.old` elsewhere) until
/// a hold read of the new version comes back clear ([`clear_swap`]).
pub fn old_exe(exe: &Path) -> PathBuf {
    if cfg!(target_os = "windows") {
        exe.with_extension("exe.old")
    } else {
        exe.with_extension("old")
    }
}

/// Where a held version that was running is put aside while the version before it goes back in its
/// place ([`roll_back`]); removed at the next start.
pub fn held_exe(exe: &Path) -> PathBuf {
    if cfg!(target_os = "windows") {
        exe.with_extension("exe.held")
    } else {
        exe.with_extension("held")
    }
}

/// A hold read after the swap, before the new version ran (the app still runs the old one, from
/// [`old_exe`]): the held version at `exe` goes and the old one takes its place again.
pub fn undo_swap(exe: &Path) -> Result<(), String> {
    let old = old_exe(exe);
    if !old.is_file() {
        return Err(format!("{} is not there to put back", old.display()));
    }
    std::fs::remove_file(exe).map_err(|e| format!("{}: {e}", exe.display()))?;
    std::fs::rename(&old, exe).map_err(|e| format!("{}: {e}", old.display()))
}

/// A hold on the version now running (read at its start, or later): it is put aside and the version
/// before it takes its place again, for the next start (or Restart). A running program can be renamed.
pub fn roll_back(exe: &Path) -> Result<(), String> {
    let old = old_exe(exe);
    if !old.is_file() {
        return Err(format!("{} is not there to go back to", old.display()));
    }
    let held = held_exe(exe);
    let _ = std::fs::remove_file(&held);
    std::fs::rename(exe, &held).map_err(|e| format!("{}: {e}", exe.display()))?;
    if let Err(e) = std::fs::rename(&old, exe) {
        let _ = std::fs::rename(&held, exe);
        return Err(format!("{}: {e}", old.display()));
    }
    Ok(())
}

/// A hold read of the version now running came back clear: the exe it replaced is no longer needed.
pub fn clear_swap(exe: &Path) {
    let old = old_exe(exe);
    if old.is_file() {
        match std::fs::remove_file(&old) {
            Ok(()) => log::info!("Updater: this version's hold read clear; the version before it ({}) is removed", old.display()),
            Err(e) => log::warn!("Updater: {} could not be removed ({e})", old.display()),
        }
    }
}

/// At a desktop's start, before anything reads the data folder `data` (src/lib.rs): move in the files
/// of the release this program belongs to when they are ready (data_sync.rs `commit`), never a held
/// release's (a hold this app read and kept: config.json `update_holds`), and say what happened in the
/// log. Nothing on a phone (src/android.rs has its own) or in a source tree.
pub fn commit_at_start(data: &Path) {
    if super::UpdateTarget::this_build() != super::UpdateTarget::Desktop {
        return;
    }
    let Some(updates) = super::updates_folder_for(data) else { return };
    let Some(root) = data.parent() else { return };
    let holds = crate::config::AppConfig::load().update_holds;
    let held = |v: &str| super::hold::held(&holds, v).is_some();
    match data_sync::commit(&updates, root, env!("CARGO_PKG_VERSION"), &data_sync::AtStart { held: &held, now: data_sync::now_secs(), drop_held_programs: true }) {
        data_sync::Commit::Nothing => {}
        data_sync::Commit::Moved { version, files } => log::info!("Updater: moved {files} files of v{version} into place"),
        data_sync::Commit::Unfinished(why) => log::warn!("Updater: the files of the update were not all moved in ({why}); the next start goes on"),
    }
}

#[cfg(test)]
#[path = "desktop_tests.rs"]
mod tests;
