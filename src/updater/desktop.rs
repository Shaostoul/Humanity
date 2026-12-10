//! The desktop's update (2026-11-29; docs/design/platforms.md "The rest of the approved list", BUG-430).
//!
//! - **The files that changed come with the program.** Before, a desktop's update replaced only its
//!   exe, so a release's assets and the data files not compiled in never reached an installed desktop.
//!   Now the release's signed data manifest is read (the release's signed manifest names its SHA-256)
//!   and compared with what this desktop's folder holds, and the files that differ, or are new, are
//!   fetched and checked into `updates/data-<version>/files/` beside the data folder ([`sync`]), BEFORE
//!   the exe is downloaded. They take their places at the next start, before anything reads them
//!   ([`commit_at_start`], data_sync.rs `commit`: all or nothing, as on the phone, never through a link).
//! - **Against what the folder holds, not the running release** (the critic's fourth and fifth looks,
//!   2026-11-29). data_sync.rs `Held` records the files of the release a fresh install came with (from
//!   that release's data manifest, [`held_files`]) and the hash of every file an update wrote since; a
//!   file whose bytes match it is untouched, any other bytes are the person's. So a sync that was
//!   skipped (the program updated without its files) is caught up at the next update, and a held
//!   version rolled back after its files moved in leaves no file behind that a later update would not
//!   correct. A release whose data manifest cannot be had never stops a sync: a file the record cannot
//!   account for is replaced with a copy kept.
//! - **A person's edits stay.** A file the person edited that the release does not change (from what the
//!   folder holds) is never touched. One the release does change gets the new version, and the person's
//!   copy is kept in `kept-edits/v<version>/` beside the data folder; the line says so once. Without the
//!   record's release manifest nothing is overwritten blind: the files wait.
//! - **Never blocks the program.** The files come one by one from GitHub's raw file host; when that
//!   host cannot serve them (a filter, or bytes that are not the signed ones), or a release changes more
//!   than data_sync's `MAX_FILES`, they come from the release's data archive instead (`HumanityOS-data-
//!   <tag>.tar.gz`, from GitHub's release host, then the project's own server), each file checked
//!   against the signed data manifest as it is unpacked. One host's bad bytes are that host failing:
//!   the next is asked. When none can, the files are tried again later by a download by itself (a few
//!   times: [`Synced::Skipped`] `again`), and then the program updates anyway (its security fixes never
//!   wait on its page files); the line says its files stay as they were, and the next update catches
//!   them up.
//! - **Install by itself, at a safe moment.** The default on the desktop too (the operator, 2026-11-28:
//!   "I feel like auto-update should be default on to protect users."): a version found is downloaded,
//!   checked and put in place by itself (`Updater::settle_desktop`), and starts the next time
//!   HumanityOS opens; the app never restarts by itself. A developer's build, and a build a script
//!   started to check it (a rig, `just launch-bg`), never updates by itself ([`dev_build`]).
//! - **A hold read after the swap still wins.** The exe the swap replaced is kept as [`old_exe`], and
//!   the copies its files replaced in `updates/replaced-<version>/`, until the next update replaces
//!   them; a hold that arrives before the new version runs puts the exe back ([`undo_swap`]), one on the
//!   version already running puts the version before it back ([`roll_back`]) and its files at the next
//!   start (data_sync.rs `put_back_marked`), and a held version's files are never moved in.

use std::cell::Cell;
use std::io::Read;
use std::path::{Path, PathBuf};

use super::data_sync::{self, DataFile, DataManifest, Held, Wanted};
use super::fetch;

/// A build that never updates by itself ([`never_by_itself`] for this process). Download on the line
/// still works.
pub fn dev_build() -> bool {
    let no_handoff = std::env::var(crate::release_update::NO_HANDOFF_ENV).ok();
    never_by_itself(&humanity_core::storage::exe_dir(), no_handoff.as_deref())
}

/// Whether a build never updates by itself: its exe (in `exe_dir`) is under a source tree (a folder
/// above it holds Cargo.toml: the `target` folder of a checkout), or a script started it to check that
/// very exe, a rig or `just launch-bg`, which set `HUMANITY_NO_HANDOFF` (`no_handoff`, release_update.rs
/// `NO_HANDOFF_ENV`; scripts/tests/rig-boot.test.js holds every script that boots the game to it). Such
/// a boot runs exactly the exe it checked, so it never swaps in a release by itself either (2026-11-29,
/// the critic's third look). The rigs' variable rather than a new one: they all set it already, for the
/// same reason. A data folder reached through a link (moved to another drive) is NOT a developer's
/// build (the critic's fourth look: it was called one): its program updates by itself, and Settings says
/// its files are left as they are (`Updater::files_left_alone`).
pub fn never_by_itself(exe_dir: &Path, no_handoff: Option<&str>) -> bool {
    exe_dir.ancestors().any(|dir| dir.join("Cargo.toml").is_file()) || crate::release_update::handoff_block_reason(no_handoff, false).is_some()
}

/// Whether the file at `path` is already `f`: the same size, then the same SHA-256.
fn holds(path: &Path, f: &DataFile) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == f.size) && data_sync::file_sha256(path).is_some_and(|h| h.eq_ignore_ascii_case(&f.sha256))
}

/// The desktop's files to fetch, and which of them replace the person's own edit (the module docs):
/// the 3D world's included, the compiled-in ones left to the program's own refresh. `held` is what the
/// folder `root` holds untouched ([`held_files`]). A file the folder already holds as the release lists
/// it is left. Absent: fetched, unless an update wrote it there before (then the person removed it, and
/// it is not filled in again; a file the install came with that the person removed comes back once, and
/// is respected from then on). Present: replaced when its bytes are what `held` names (untouched);
/// left alone when they are not but the release does not change what `held` names (the person's edit);
/// otherwise replaced with the person's copy kept (an edit the release changes, or a file the record
/// cannot account for: an install whose own release's data manifest could not be had). An absent file
/// the install's own release listed is one the install never had (a bare program holds only what it
/// unpacks itself): it goes in `never_had`, apart, for [`sync`] to fetch or ask about first.
pub fn plan(manifest: &DataManifest, held: &Held, root: &Path) -> Planned {
    let mut wanted = Wanted::default();
    let mut never_had = Wanted::default();
    let mut keep = Vec::new();
    for f in &manifest.files {
        // An optional file the person removed (2026-12-09, the map packs: Settings > Data's Remove
        // leaves a mark beside them) stays removed. One the desktop never had is fetched like any file
        // the install never had: the phone leaves the packs to the person (`data_sync::not_asked_for`),
        // but the desktop's 3D world draws its ground from them, and asking the phone's question here
        // left a bare program without them, never offered (BUG-482, the seam review, 2026-12-09).
        if f.compiled_in || !data_sync::safe_path(&f.path) || data_sync::removed_by_person(root, f) {
            continue;
        }
        let at = root.join(&f.path);
        if holds(&at, f) {
            continue;
        }
        if !at.is_file() {
            // 2026-11-29, the critic's fifth look: every file the install's release listed counted as
            // held, so a folder that never had some (a bare program, holding only what it unpacks
            // itself) never got them. Only a file an update wrote counts as removed when it is gone.
            if held.files.contains_key(&f.path) {
                continue;
            }
            let set = if held.base_files.contains_key(&f.path) { &mut never_had } else { &mut wanted };
            set.bytes += f.size;
            set.files.push(f.clone());
            continue;
        }
        let expected = held.expected(&f.path);
        let now = data_sync::file_sha256(&at).unwrap_or_default();
        let untouched = expected.is_some_and(|e| e.eq_ignore_ascii_case(&now));
        if !untouched {
            // The person's: left alone when the release does not change what the folder held.
            if expected.is_some_and(|e| e.eq_ignore_ascii_case(&f.sha256)) {
                continue;
            }
            keep.push(f.path.clone());
        }
        wanted.bytes += f.size;
        wanted.files.push(f.clone());
    }
    Planned { wanted, keep, never_had }
}

/// What [`plan`] found: the files to fetch, which of them replace the person's own edit, and apart the
/// files the install never had.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Planned {
    pub wanted: Wanted,
    pub keep: Vec<String>,
    pub never_had: Wanted,
}

/// In a desktop's updates folder: the files an update left out because the install never had them and
/// together they come to more than data/updater/large_download.json's limit, and the person has not said
/// yes ([`LeftOut`]; the operator, 2026-11-29: a bare program's first update would otherwise fetch about
/// 557 MB by itself). Settings and the update line offer them from it.
pub const LEFT_OUT_NAME: &str = "data-left-out.json";

/// The files an update left out (the release they are of, how many, their bytes).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LeftOut {
    pub version: String,
    pub files: usize,
    pub bytes: u64,
}

/// What the last update left out, when it left anything.
pub fn left_out_of(updates: &Path) -> Option<LeftOut> {
    serde_json::from_slice(&std::fs::read(updates.join(LEFT_OUT_NAME)).ok()?).ok()
}

/// What syncing a release's files needs on the download's thread ([`sync`]).
#[derive(Debug, Clone)]
pub struct Job {
    /// The release's tag (`v0.1600.8`) and the version running (`0.1600.7`: what a folder with no
    /// record yet counts as having come with).
    pub tag: String,
    pub running: String,
    /// The release's data manifest on the release.
    pub data_manifest_url: Option<String>,
    /// Where any release's own files are: `<releases>/v<version>/<name>` (GitHub's release host; a
    /// test's server), for the data manifest of the release the install came with ([`held_files`]).
    pub releases: String,
    /// The release's data archive: its addresses (GitHub's release host, then the project's servers)
    /// and its size from the release's asset list (never more is read).
    pub archive_urls: Vec<String>,
    pub archive_size: u64,
    /// The folder above the data folder (the files' places) and the updates folder beside it.
    pub root: PathBuf,
    pub updates: PathBuf,
    /// Where the files are fetched one by one (data_sync.rs `SOURCE`; a test's server).
    pub sources: Vec<String>,
    /// The files the install never had: fetched with the others when the person said yes
    /// (`fetch_never_had`) or when they come to no more than `ask_above` bytes
    /// (data/updater/large_download.json); otherwise left out, and offered ([`LEFT_OUT_NAME`]).
    pub fetch_never_had: bool,
    pub ask_above: u64,
}

/// What a sync came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Synced {
    /// The files are staged for the release's program (how many, and how many replace an edit).
    Staged { files: usize, kept: usize },
    /// Nothing staged: why (said small on the line, logged), and whether trying again later may bring
    /// them (a host or the network failed, or a stop) rather than never (the release has no data
    /// manifest). A download by itself tries again a few times, counted across starts
    /// ([`files_tries`]); then the program updates anyway, and the next update catches the files up.
    Skipped { why: String, again: bool },
}

fn skipped(why: impl Into<String>) -> Synced {
    Synced::Skipped { why: why.into(), again: true }
}

/// The data manifest `name` names in a signed release manifest (already checked): its SHA-256.
fn listed_sha(manifest: &humanity_protocol::release_signature::ReleaseManifest, name: &str) -> Option<String> {
    manifest.artifacts.iter().find(|a| a.name == name).map(|a| a.sha256.to_ascii_lowercase())
}

/// Why the data manifest of the release an install came with is not to hand ([`held_files`]).
enum Base {
    /// It is not there (the release never had one, or was never published): never asked again.
    Missing(String),
    /// The network: asked again at the next update.
    Failed(String),
}

/// The data manifest of the release an install came with, from the release host. WHY NOT ITS SIGNED
/// MANIFEST (the critic's fifth look, 2026-11-29: requiring it, an install of a release that carries
/// none, v0.1576.0 among many, never got a data file again, and its every download by itself waited
/// minutes): this manifest only tells the person's edits from the files the install came with (whether
/// a differing file is replaced silently, left alone, or replaced with a copy kept); every byte an
/// update installs is still checked against the TARGET release's signed manifest. A host that lied in
/// it could at most leave a file stale or keep a needless copy, which it could do by not answering.
/// WHY NOT A COPY INSIDE THE DOWNLOAD: the program alone (the in-app update's download, and a bare-exe
/// install) can carry no such list (it is a megabyte, of files hashed across a gigabyte), while the
/// release host serves every published release's, the same file the release's signed manifest names
/// when it has one.
fn base_manifest(job: &Job, version: &str) -> Result<DataManifest, Base> {
    let version = version.trim_start_matches('v');
    let url = format!("{}/v{version}/data-manifest-v{version}.json", job.releases.trim_end_matches('/'));
    let response = match fetch::agent().get(&url).header("User-Agent", "HumanityOS-Updater").call() {
        Ok(r) => r,
        Err(ureq::Error::StatusCode(404 | 410)) => return Err(Base::Missing(format!("{url} is not there"))),
        Err(e) => return Err(Base::Failed(format!("{url}: {e}"))),
    };
    let mut bytes = Vec::new();
    response.into_body().into_reader().take(data_sync::MANIFEST_MAX_BYTES + 1).read_to_end(&mut bytes).map_err(|e| Base::Failed(format!("{url}: {e}")))?;
    if bytes.len() as u64 > data_sync::MANIFEST_MAX_BYTES {
        return Err(Base::Missing(format!("{url} is larger than any data manifest")));
    }
    // Its own hash: read for what it says, not vouched for (above).
    let own = {
        use sha2::Digest;
        hex::encode(sha2::Sha256::digest(&bytes))
    };
    data_sync::parse_manifest(&bytes, &own, version).map_err(Base::Missing)
}

/// What this desktop's folder holds (data_sync.rs `Held`). A folder with no record yet counts as having
/// come with the running release (a fresh install), and that is written down at once, so an update that
/// installs its program without its files leaves the folder still counted as that release's. While the
/// record names that release, its data manifest is read ([`base_manifest`]): found, it is written into
/// the record; not there (a release that never had one, a version never published), the record stops
/// asking for good and counts only what updates wrote; not reachable just now, it is asked again at the
/// next update and this one plans with what it has. It never stops a sync: a file the record cannot
/// account for is replaced with a copy kept (plan), so nothing is lost and nothing waits for ever.
pub fn held_files(job: &Job) -> Held {
    let mut record = data_sync::held_of(&job.updates).unwrap_or_else(|| Held { base: Some(job.running.trim_start_matches('v').to_string()), ..Default::default() });
    if let Some(base) = record.base.clone() {
        match base_manifest(job, &base) {
            Ok(m) => {
                record.base_files = m.files.iter().filter(|f| !f.compiled_in && data_sync::safe_path(&f.path)).map(|f| (f.path.clone(), f.sha256.to_ascii_lowercase())).collect();
                record.base = None;
            }
            Err(Base::Missing(why)) => {
                log::warn!("Updater: the data manifest of v{base}, which this install came with, cannot be had ({why}); files no update wrote are kept as copies when an update replaces them");
                record.base = None;
            }
            Err(Base::Failed(why)) => log::info!("Updater: the data manifest of v{base} could not be read just now ({why}); asked again at the next update"),
        }
    }
    if let Err(e) = data_sync::write_held(&job.updates, &record) {
        log::warn!("Updater: what this folder holds could not be written down ({e})");
    }
    record
}

/// In a desktop's updates folder: how many times a download by itself found a release's files could
/// not come ([`note_files_try`]), counted across starts (the critic's fifth look: counted in memory, each
/// start waited minutes again, and a short one never installed the program).
pub const FILES_TRIES_NAME: &str = "data-files-tries.txt";

/// How many times the files of `version` could not come, across starts.
pub fn files_tries(updates: &Path, version: &str) -> u32 {
    let text = std::fs::read_to_string(updates.join(FILES_TRIES_NAME)).unwrap_or_default();
    let mut lines = text.lines();
    match (lines.next(), lines.next()) {
        (Some(v), Some(n)) if v.trim() == version.trim_start_matches('v') => n.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

/// Count one more time the files of `version` could not come.
pub fn note_files_try(updates: &Path, version: &str) {
    let n = files_tries(updates, version) + 1;
    let _ = std::fs::create_dir_all(updates);
    if let Err(e) = std::fs::write(updates.join(FILES_TRIES_NAME), format!("{}\n{n}\n", version.trim_start_matches('v'))) {
        log::warn!("Updater: the tries of {version}'s files could not be counted ({e})");
    }
}

/// Fetch and check the files of the release `job` names that this desktop needs ([`plan`]) into its
/// staging folder, marked ready for the release's program, so the next start moves them in. `signed`
/// is the release's signed manifest, already checked. One by one from the raw file host, else from the
/// release's data archive ([`stage_from_archive`]); when neither can, [`Synced::Skipped`]. `progress`
/// is told the share done and answers whether to go on; a stop stops every route.
pub fn sync(job: &Job, signed: &humanity_protocol::release_signature::ReleaseManifest, progress: &mut dyn FnMut(f32) -> bool) -> Synced {
    let version = job.tag.trim_start_matches('v');
    let name = format!("data-manifest-v{version}.json");
    let (Some(sha), Some(url)) = (listed_sha(signed, &name), job.data_manifest_url.as_deref()) else {
        return Synced::Skipped { why: format!("{} lists no data manifest", job.tag), again: false };
    };
    let bytes = match data_sync::get_capped(url) {
        Ok(b) => b,
        Err(e) => return skipped(format!("its data manifest could not be fetched ({e})")),
    };
    let manifest = match data_sync::parse_manifest(&bytes, &sha, version) {
        Ok(m) => m,
        Err(e) => return skipped(format!("its data manifest is not the signed one ({e})")),
    };
    // Never against a folder half put back (a held version's files still going back: the critic's
    // fifth look); the files wait for the start that finishes it.
    if data_sync::put_back_pending(&job.updates) {
        return skipped("the files of a held version are still going back, so nothing is planned against a folder half put back");
    }
    // One sync at a time plans and stages, from the record to the ready mark (data_sync.rs `StageLock`): a
    // second waits, then plans against what the first left.
    let _lock = match data_sync::StageLock::take(&job.updates) {
        Ok(lock) => lock,
        Err(why) => return skipped(why),
    };
    let held = held_files(job);
    let Planned { mut wanted, keep, never_had } = plan(&manifest, &held, &job.root);
    // The files the install never had: asked about first when they come to more than the limit (the
    // operator, 2026-11-29), never holding anything else back; the program and the other files come
    // as always.
    let left_out = !never_had.files.is_empty() && !job.fetch_never_had && never_had.bytes > job.ask_above;
    if left_out {
        let left = LeftOut { version: version.to_string(), files: never_had.files.len(), bytes: never_had.bytes };
        log::info!("Updater: {} would bring {} files ({} bytes) this install never had; they wait for the person's yes", job.tag, left.files, left.bytes);
        if let Err(e) = std::fs::create_dir_all(&job.updates).and_then(|()| std::fs::write(job.updates.join(LEFT_OUT_NAME), serde_json::to_vec(&left).unwrap_or_default())) {
            log::warn!("Updater: what {} leaves out could not be noted ({e})", job.tag);
        }
    } else {
        wanted.bytes += never_had.bytes;
        wanted.files.extend(never_had.files);
    }
    log::info!("Updater: {} brings {} files ({} bytes) to this desktop, {} of them over the person's own edit", job.tag, wanted.files.len(), wanted.bytes, keep.len());
    // What the updates had written into the folder when this plan was made (data_sync.rs `Ready::
    // planned_against`): a roll back's put back before the move makes the start drop these files.
    let stamp = data_sync::held_stamp(&held);
    let staged = stage_planned(job, &wanted.files, &keep, &stamp, progress);
    // The note of files left out goes only once they are staged (the critic's eighth look: it went before,
    // so a sync that then failed left nothing to offer them again).
    if matches!(staged, Synced::Staged { .. }) && !left_out {
        let _ = std::fs::remove_file(job.updates.join(LEFT_OUT_NAME));
    }
    staged
}

/// Stage the planned `files` of `job`'s release (one by one, else from its data archive), from making
/// room to the ready mark; the caller holds the staging lock ([`sync`]).
fn stage_planned(job: &Job, files: &[DataFile], keep: &[String], stamp: &str, progress: &mut dyn FnMut(f32) -> bool) -> Synced {
    let staging = data_sync::staging_dir(&job.updates, &job.tag);
    if let Err(why) = data_sync::make_room(&job.updates, &job.tag) {
        return skipped(why);
    }
    let total = files.iter().map(|f| f.size).sum::<u64>().max(1) as f64;
    let staged = Synced::Staged { files: files.len(), kept: keep.len() };
    // Thousands of single files: the archive is the better download (data_sync.rs MAX_FILES).
    if files.len() <= data_sync::MAX_FILES {
        let sources: Vec<&str> = job.sources.iter().map(String::as_str).collect();
        match data_sync::stage_keeping(&job.tag, &job.tag, files, keep, Some(stamp), &staging, &sources, &mut |done| progress((done as f64 / total) as f32)) {
            Ok(()) => return staged,
            Err(data_sync::StageError::Stopped) => return skipped(fetch::STOPPED),
            // The raw file host failed, or served bytes that are not the signed ones (the bad file
            // alone was dropped): the archive's hosts are asked instead.
            Err(e) => log::warn!("Updater: the files of {} could not be fetched one by one ({e:?}); the release's data archive instead", job.tag),
        }
    } else {
        log::info!("Updater: {} changes {} files, more than {}: the release's data archive instead", job.tag, files.len(), data_sync::MAX_FILES);
    }
    match stage_from_archive(job, files, keep, stamp, &staging, progress) {
        Ok(()) => staged,
        Err(ArchiveError::Stopped) => skipped(fetch::STOPPED),
        Err(ArchiveError::Failed(why)) => skipped(format!("its files could not be fetched, one by one or from its data archive ({why})")),
    }
}

/// Why reading the data archive stopped.
#[derive(Debug)]
enum ArchiveError {
    /// The host failed: the network, the archive's shape, or bytes that are not the signed ones (a
    /// host's bad bytes are that host failing, never a refusal of the release: the critic's fourth look,
    /// 2026-11-29). The next host is asked.
    Failed(String),
    /// Told to stop ("Only while charging"): no other host is asked.
    Stopped,
}

/// Stage `files` from the release's data archive (`job.archive_urls` in order, at most
/// `job.archive_size` bytes read from each), each file written beside its place in the staging folder
/// while its SHA-256 is worked out, kept only when it is the one the signed data manifest names; the
/// other files in the archive are read past. Then the ready mark (data_sync.rs `stage_keeping`, which
/// finds every file already staged).
fn stage_from_archive(job: &Job, files: &[DataFile], keep: &[String], stamp: &str, staging: &Path, progress: &mut dyn FnMut(f32) -> bool) -> Result<(), ArchiveError> {
    let mut last = String::from("the release carries no data archive");
    for url in &job.archive_urls {
        match read_archive(url, job.archive_size, files, staging, progress) {
            Ok(()) => {
                return data_sync::stage_keeping(&job.tag, &job.tag, files, keep, Some(stamp), staging, &[], &mut |_| true).map_err(|e| ArchiveError::Failed(format!("{e:?}")));
            }
            Err(ArchiveError::Stopped) => return Err(ArchiveError::Stopped),
            Err(ArchiveError::Failed(e)) => {
                log::warn!("Updater: the data archive at {url} could not be used ({e}); the next host is asked");
                last = e;
            }
        }
    }
    Err(ArchiveError::Failed(last))
}

/// How often a download asks again whether to go on, at the least (the charger, for "Only while
/// charging"): every this many bytes read, whatever is being read past.
const ASK_EVERY_BYTES: u64 = 1024 * 1024;

/// The archive's bytes as they arrive, counted: `progress` is told the share read every
/// [`ASK_EVERY_BYTES`] (2026-11-29, the critic's fourth look: it was told only when a wanted file
/// finished, so hundreds of megabytes of files read past came down unasked), and a "stop" ends the
/// read (`stopped` says so, through the gzip reader's own errors).
struct Counted<'a, R> {
    inner: R,
    read: u64,
    asked_at: u64,
    total: u64,
    progress: &'a mut dyn FnMut(f32) -> bool,
    stopped: &'a Cell<bool>,
}

impl<R: Read> Read for Counted<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.read == 0 || self.read >= self.asked_at + ASK_EVERY_BYTES {
            self.asked_at = self.read;
            let share = if self.total > 0 { self.read as f32 / self.total as f32 } else { 0.0 };
            if !(self.progress)(share) {
                self.stopped.set(true);
                return Err(std::io::Error::other(fetch::STOPPED));
            }
        }
        let n = self.inner.read(buf)?;
        self.read += n as u64;
        Ok(n)
    }
}

/// One address's data archive, gzip then tar, read once from start to end ([`stage_from_archive`]).
fn read_archive(url: &str, size: u64, files: &[DataFile], staging: &Path, progress: &mut dyn FnMut(f32) -> bool) -> Result<(), ArchiveError> {
    let failed = |e: String| ArchiveError::Failed(e);
    let response = fetch::agent().get(url).header("User-Agent", "HumanityOS-Updater").call().map_err(|e| failed(format!("{url}: {e}")))?;
    let cap = if size > 0 { size } else { u64::MAX };
    let stopped = Cell::new(false);
    let counted = Counted { inner: response.into_body().into_reader().take(cap), read: 0, asked_at: 0, total: size, progress, stopped: &stopped };
    let mut gz = flate2::read::GzDecoder::new(counted);
    let mut left: std::collections::HashMap<&str, &DataFile> = files.iter().map(|f| (f.path.as_str(), f)).collect();
    let base = staging.join(data_sync::FILES_DIR);
    let walked = for_each_entry(&mut gz, &mut |name, len, reader| {
        let Some(f) = left.remove(name) else {
            return std::io::copy(&mut reader.take(len), &mut std::io::sink()).map(|_| true).map_err(|e| failed(format!("{url}: {e}")));
        };
        if len != f.size {
            return Err(failed(format!("{}: the archive holds {len} bytes, the signed record names {}", f.path, f.size)));
        }
        let dest = base.join(&f.path);
        if let Some(dir) = dest.parent() {
            std::fs::create_dir_all(dir).map_err(|e| failed(format!("{}: {e}", dir.display())))?;
        }
        let part = PathBuf::from(format!("{}.part", dest.display()));
        let sha = write_hashed(&mut reader.take(len), &part).map_err(|e| failed(format!("{}: {e}", part.display())))?;
        if !sha.eq_ignore_ascii_case(&f.sha256) {
            let _ = std::fs::remove_file(&part);
            return Err(failed(format!("{}: the signed record names {}, the archive's copy is {sha}", f.path, f.sha256)));
        }
        std::fs::rename(&part, &dest).map_err(|e| failed(format!("{}: {e}", dest.display())))?;
        Ok(!left.is_empty())
    });
    if stopped.get() {
        return Err(ArchiveError::Stopped);
    }
    walked?;
    if let Some(missing) = left.keys().next() {
        return Err(failed(format!("{missing}: the signed record lists it, this data archive does not hold it")));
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

/// The most a GNU long name (`L`) or pax header (`x`) entry may hold (2026-11-29, the critic's fourth
/// look: one was read whole with no limit, so a hostile host's entry of gigabytes, which gzips about a
/// thousand to one, exhausted memory and ended the app). A real one is a single path, a few hundred
/// bytes at most.
const NAME_ENTRY_MAX: u64 = 64 * 1024;

/// Walk a tar stream (GNU tar's, as `tar czf` writes the release's data archive): `entry(name, len,
/// reader)` for each regular file, which must read exactly `len` bytes and answers whether to go on.
/// GNU long names (`L`) and pax headers (`x`, a `path=` record) name the entry after them, each at most
/// [`NAME_ENTRY_MAX`] bytes and UTF-8 (never read lossily). A name in the header itself (its name and
/// prefix fields, at most 255 bytes) is read lossily: one that is not UTF-8 matches no listed file and
/// is read past. Folders and global pax headers are read past; links and every other kind are refused
/// (an update never writes one). The end is two zero blocks, or the end of the stream.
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
                if len > NAME_ENTRY_MAX {
                    return Err(failed(format!("an archive name entry of {len} bytes, past the {} KiB a name may take", NAME_ENTRY_MAX / 1024)));
                }
                let mut text = Vec::new();
                (&mut *reader).take(padded).read_to_end(&mut text).map_err(|e| failed(format!("the archive ends early: {e}")))?;
                text.truncate(len as usize);
                let text = String::from_utf8(text).map_err(|_| failed("an archive name entry is not UTF-8".into()))?;
                long_name = if kind == b'L' { Some(text.split('\0').next().unwrap_or("").trim_end_matches('/').to_string()) } else { pax_path(&text) };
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

/// A header's text field (at most 155 bytes): up to its first NUL.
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
fn pax_path(text: &str) -> Option<String> {
    text.lines().find_map(|line| line.split_once(' ').and_then(|(_, rec)| rec.strip_prefix("path=")).map(str::to_string))
}

/// Where the exe a swap replaced is kept (`HumanityOS.exe.old` on Windows, `<name>.old` elsewhere) until
/// the next update's swap replaces it (2026-11-29, the critic's fourth look: it was removed once the new
/// version's first hold read came back clear, so a hold published later could not roll back).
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
/// [`old_exe`]): the held version at `exe` goes and the old one takes its place again. Its files were
/// only staged, never moved in (the caller drops them).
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
/// The files its start moved in go back at that next start, before anything reads them (the caller
/// marks them: data_sync.rs `mark_put_back`).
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

/// At a desktop's start, before anything reads the data folder `data` (src/lib.rs): first, when a held
/// version was rolled back, the files its update brought go and the copies they replaced come back
/// (data_sync.rs `put_back_marked`); then a folder with no record of what it holds is counted as this
/// release's (a fresh install: data_sync.rs `Held`); then the files of the release this program belongs
/// to move in when they are ready (data_sync.rs `commit`), never a held release's (a hold this app read
/// and kept: config.json `update_holds`), and the log says what happened. Nothing on a phone
/// (src/android.rs has its own) or in a folder that is not the game's own copy.
pub fn commit_at_start(data: &Path) {
    if super::UpdateTarget::this_build() != super::UpdateTarget::Desktop {
        return;
    }
    let Some(updates) = super::updates_folder_for(data) else { return };
    let Some(root) = data.parent() else { return };
    // One copy of the app at a time moves files (the critic's fifth look: two started at once could
    // run the same move twice); a second waits here until the first is done, then finds nothing to do.
    let _lock = match data_sync::MoveLock::take(&updates) {
        Ok(lock) => lock,
        Err(e) => {
            log::warn!("Updater: the updates folder could not be locked ({e}); no files are moved this start");
            return;
        }
    };
    let holds = crate::config::AppConfig::load().update_holds;
    let held = |v: &str| super::hold::held(&holds, v).is_some();
    // The one start sequence (data_sync.rs `start`): the trash, a held version's files put back, the
    // record of what the folder holds, then the commit.
    match data_sync::start(&updates, root, env!("CARGO_PKG_VERSION"), &data_sync::AtStart { held: &held, now: data_sync::now_secs(), desktop: true }) {
        data_sync::Commit::Nothing => {}
        data_sync::Commit::Moved { version, files } => log::info!("Updater: moved {files} files of v{version} into place"),
        data_sync::Commit::Unfinished(why) => log::warn!("Updater: the files of the update were not all moved in ({why}); the next start goes on"),
    }
}

#[cfg(test)]
#[path = "desktop_tests.rs"]
mod tests;
