//! The desktop's update (2026-11-29; docs/design/platforms.md "The rest of the approved list", BUG-430).
//!
//! - **The files that changed come with the program.** Before, a desktop's update replaced only its
//!   exe, so a release's assets and the data files not compiled in never reached an installed desktop.
//!   Now the release's signed data manifest is read (the release's signed manifest names its SHA-256)
//!   and compared with the running release's own (its signed manifest names that one's), and the files
//!   that changed between the two, or are new, are fetched and checked one by one into
//!   `updates/data-<version>/files/` beside the data folder ([`sync`]), BEFORE the exe is downloaded,
//!   so a stopped sync costs nothing of the exe. They take their places at the next start, before
//!   anything reads them ([`commit_at_start`], data_sync.rs `commit`: all or nothing, as on the phone).
//!   A file that did not change between the releases is never touched, so a person's edit of it stays,
//!   and a file the folder never held is fetched only when it is new in the release, so an update never
//!   fills a folder that was installed without something. Never into a source tree's folder or one
//!   reached through a link (the data refresh's rule, `updates_folder_for`).
//! - **Install by itself, at a safe moment.** The default on the desktop too (the operator, 2026-11-28:
//!   "I feel like auto-update should be default on to protect users."): a version found is downloaded,
//!   checked and put in place by itself ([`Updater::settle_desktop`]), and starts the next time
//!   HumanityOS opens. The swap never touches the running app, so the only unsafe moment would be a
//!   restart, and the desktop never restarts by itself: a desktop gives no signal as clear as a phone's
//!   "the person left the app" (a window in the tray would come back to the front by itself), and the
//!   next start is always a safe moment. A developer's build never updates by itself ([`dev_build`]).
//!   A download by itself that stops (a dropped connection, the hold unreadable just before the swap,
//!   its checked download kept) is tried again with the doubling wait.

use std::path::{Path, PathBuf};

use super::data_sync::{self, DataFile, DataManifest, Wanted};
use super::{fetch, http_get_bytes};

/// A build run from a source tree (its exe under a folder that holds Cargo.toml, the `target` folder
/// of a checkout, or its data folder a source tree's): it never updates by itself, so a developer's
/// build is never replaced by a release behind their back. Download on the line still works.
pub fn dev_build() -> bool {
    let exe_in_tree = humanity_core::storage::exe_dir().ancestors().any(|dir| dir.join("Cargo.toml").is_file());
    exe_in_tree || super::desktop_updates_folder().is_none()
}

/// Whether the file at `path` is already `f`: the same size, then the same SHA-256.
fn holds(path: &Path, f: &DataFile) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == f.size) && data_sync::file_sha256(path).is_some_and(|h| h.eq_ignore_ascii_case(&f.sha256))
}

/// The desktop's files to fetch (the module docs): the 3D world's included, the compiled-in ones left to
/// the program's own refresh. With the running release's data manifest (`own`): each file that changed
/// between the two releases or is new in this one, when the folder `root` does not already hold it as
/// listed, and only if the folder holds it at all or it is new. Without `own` (its manifest could not be
/// read): each file the folder holds whose bytes differ.
pub fn plan(manifest: &DataManifest, own: Option<&DataManifest>, root: &Path) -> Wanted {
    let mut wanted = Wanted::default();
    for f in &manifest.files {
        if f.compiled_in || !data_sync::safe_path(&f.path) {
            continue;
        }
        let before = own.map(|o| o.files.iter().find(|g| g.path == f.path));
        let at = root.join(&f.path);
        let take = match before {
            // Unchanged between the releases: never touched (a person's edit stays).
            Some(Some(g)) if g.sha256.eq_ignore_ascii_case(&f.sha256) => false,
            // Changed: where the folder holds it.
            Some(Some(_)) => at.is_file(),
            // New in this release.
            Some(None) => true,
            // No word on the running release: what the folder holds.
            None => at.is_file(),
        };
        if take && !holds(&at, f) {
            wanted.bytes += f.size;
            wanted.files.push(f.clone());
        }
    }
    wanted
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
    /// The folder above the data folder (the files' places) and the updates folder beside it.
    pub root: PathBuf,
    pub updates: PathBuf,
    /// Where the files are fetched (data_sync.rs `SOURCE`; a test's server).
    pub sources: Vec<String>,
    /// The release keys the running release's manifest is checked with (the compiled-in ones).
    pub keys: humanity_protocol::release_signature::SigningPubkeys,
}

/// The data manifest `name` names in a signed release manifest (already checked): its SHA-256.
fn listed_sha(manifest: &humanity_protocol::release_signature::ReleaseManifest, name: &str) -> Option<String> {
    manifest.artifacts.iter().find(|a| a.name == name).map(|a| a.sha256.to_ascii_lowercase())
}

/// The running release's data manifest, when its signed manifest can be read, checks out (both
/// signatures, its version the running one) and lists it, and the file matches.
fn own_manifest(job: &Job) -> Option<DataManifest> {
    let manifest = http_get_bytes(&job.own_manifest_url).ok()?;
    let sig = http_get_bytes(&job.own_sig_url).ok()?;
    let sig: humanity_protocol::release_signature::ManifestSignature = serde_json::from_slice(&sig).ok()?;
    humanity_protocol::release_signature::verify_manifest_bytes_with(&manifest, &sig, &job.keys).ok()?;
    let m: humanity_protocol::release_signature::ReleaseManifest = serde_json::from_slice(&manifest).ok()?;
    let running = job.running.trim_start_matches('v');
    if m.version.trim_start_matches('v') != running {
        return None;
    }
    let sha = listed_sha(&m, &format!("data-manifest-v{running}.json"))?;
    let bytes = data_sync::get_capped(&job.own_data_manifest_url).ok()?;
    data_sync::parse_manifest(&bytes, &sha, running).ok()
}

/// Fetch and check the files of the release `job` names that this desktop needs ([`plan`]) into its
/// staging folder, marked ready for the release's program, so the next start moves them in. `signed` is
/// the release's signed manifest, already checked. Answers how many files were staged; nothing to do
/// (the release lists no data manifest) is `Ok(0)`. `progress` is told the share done and answers
/// whether to go on.
pub fn sync(job: &Job, signed: &humanity_protocol::release_signature::ReleaseManifest, progress: &mut dyn FnMut(f32) -> bool) -> Result<usize, String> {
    let version = job.tag.trim_start_matches('v');
    let name = format!("data-manifest-v{version}.json");
    let (Some(sha), Some(url)) = (listed_sha(signed, &name), job.data_manifest_url.as_deref()) else {
        log::info!("Updater: {} lists no data manifest; only its program updates", job.tag);
        return Ok(0);
    };
    let manifest = data_sync::parse_manifest(&data_sync::get_capped(url)?, &sha, version)?;
    let own = own_manifest(job);
    if own.is_none() {
        log::warn!("Updater: the running release's data manifest could not be read; only files this folder holds that differ are fetched");
    }
    let wanted = plan(&manifest, own.as_ref(), &job.root);
    log::info!("Updater: {} brings {} changed files ({} bytes) to this desktop", job.tag, wanted.files.len(), wanted.bytes);
    let staging = data_sync::staging_dir(&job.updates, &job.tag);
    data_sync::drop_older_staging(&job.updates, &job.tag);
    let total = wanted.bytes.max(1) as f64;
    let sources: Vec<&str> = job.sources.iter().map(String::as_str).collect();
    data_sync::stage(&job.tag, &job.tag, &wanted.files, &staging, &sources, &mut |done| progress((done as f64 / total) as f32)).map_err(|e| match e {
        data_sync::StageError::Stopped => fetch::STOPPED.to_string(),
        data_sync::StageError::Failed(e) => e,
        data_sync::StageError::Mismatch { path, expected, got } => {
            let _ = std::fs::remove_dir_all(&staging);
            format!("{path} does not match the release's signed record (listed {expected}, got {got})")
        }
    })?;
    Ok(wanted.files.len())
}

/// At a desktop's start, before anything reads the data folder `data` (src/lib.rs): move in the files
/// of the release this program belongs to when they are ready (data_sync.rs `commit`), and say what
/// happened in the log. Nothing on a phone (src/android.rs has its own) or in a source tree.
pub fn commit_at_start(data: &Path) {
    if super::UpdateTarget::this_build() != super::UpdateTarget::Desktop {
        return;
    }
    let Some(updates) = super::updates_folder_for(data) else { return };
    let Some(root) = data.parent() else { return };
    let holds = crate::config::AppConfig::load().update_holds;
    let held = |v: &str| super::hold::held(&holds, v).is_some();
    match data_sync::commit(&updates, root, env!("CARGO_PKG_VERSION"), &data_sync::AtStart { held: &held, now: data_sync::now_secs() }) {
        data_sync::Commit::Nothing => {}
        data_sync::Commit::Moved { version, files } => log::info!("Updater: moved {files} files of v{version} into place"),
        data_sync::Commit::Unfinished(why) => log::warn!("Updater: the files of the update were not all moved in ({why}); the next start goes on"),
    }
}

#[cfg(test)]
#[path = "desktop_tests.rs"]
mod tests;
