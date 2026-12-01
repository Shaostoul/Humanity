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
//!   in the OS dir. The main menu shows the "where should HumanityOS keep
//!   your files?" chooser BEFORE identity creation, so nothing is written
//!   until the user decides. (GUI-first rule: the choice is an in-app step,
//!   never a CLI flag.)
//!
//! Detection checks for meaningful CONTENT (config.json / data/ / saves/),
//! not the bare OS root dir — `AppConfig::config_path()` historically
//! `create_dir_all`s the root as a side effect, and an empty root must not
//! flip a fresh machine to Installed.

use std::path::{Path, PathBuf};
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
/// Settings > Audio > Sound levels read a relative "data" (BUG-268), so they worked only when the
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
    extract_data_if_needed();
    log::info!("Storage mode chosen: Portable ({})", exe_dir().display());
}

/// Where the encrypted-identity config.json lives for the current mode.
/// `None` = caller should use its OS-dir logic (Installed/Legacy/Undecided).
pub fn portable_config_path() -> Option<PathBuf> {
    (mode() == StorageMode::Portable).then(|| exe_dir().join("config.json"))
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

/// Recursively copy a directory tree (regular files only). Returns the number
/// of files copied. A missing source is Ok(0) — "nothing to move" is a valid
/// migration state, not an error.
fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<u32> {
    if !src.exists() {
        return Ok(0);
    }
    let mut copied = 0u32;
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copied += copy_tree(&entry.path(), &to)?;
        } else if ty.is_file() {
            std::fs::copy(entry.path(), &to)?;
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

/// The per-user subtrees a migration carries (config.json is handled apart).
const MIGRATE_DIRS: &[&str] = &["data", "saves", "logs", "backups", "cache"];

/// Copy config.json (the ENCRYPTED IDENTITY) preserving any existing
/// destination copy as `config.json-backup[-N]` first — an identity file is
/// never overwritten, period, even though the source is always the live copy
/// (adversarial-review hardening, 2026-07-07).
fn copy_identity(src: &Path, dst: &Path) -> Result<u32, String> {
    if !src.is_file() {
        return Ok(0);
    }
    if dst.is_file() {
        let backup = unique_backup_name(dst);
        std::fs::rename(dst, &backup)
            .map_err(|e| format!("could not back up the existing {}: {e}", dst.display()))?;
    }
    std::fs::copy(src, dst).map_err(|e| e.to_string())?;
    Ok(1)
}

/// Switch a per-user (or legacy) install to PORTABLE: copy the install beside
/// the exe, then write the marker LAST. Originals stay in place as a backup.
/// Err = nothing was committed (the marker is only written on full success).
pub fn migrate_to_portable() -> Result<String, String> {
    let exe = exe_dir();
    let mut copied = 0u32;
    match mode() {
        StorageMode::Portable => return Err("Already in portable mode.".into()),
        StorageMode::Undecided => {
            return Err("Choose a storage location first (first-boot chooser).".into())
        }
        StorageMode::Installed => {
            let root = os_root().ok_or("No per-user folder resolvable on this system.")?;
            copied += copy_identity(&root.join("config.json"), &exe.join("config.json"))?;
            for d in MIGRATE_DIRS {
                copied += copy_tree(&root.join(d), &exe.join(d)).map_err(|e| e.to_string())?;
            }
        }
        StorageMode::LegacyBesideExe => {
            // Live game data already sits beside the exe — copy only the
            // per-user pieces (identity/saves/logs), and NOT the per-user
            // `data` dir, which would clobber live modded files with stale ones.
            if let Some(root) = os_root() {
                copied += copy_identity(&root.join("config.json"), &exe.join("config.json"))?;
                for d in MIGRATE_DIRS.iter().filter(|d| **d != "data") {
                    copied += copy_tree(&root.join(d), &exe.join(d)).map_err(|e| e.to_string())?;
                }
            }
        }
    }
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
    Ok(format!(
        "Copied {copied} files next to the app. Your old copies remain in the user folder as a backup. Restart HumanityOS to finish."
    ))
}

/// Switch a PORTABLE install back to per-user: copy everything into the OS
/// per-user folder, rename the exe-side `data` dir to a backup name (so
/// next-boot detection lands on Installed, not LegacyBesideExe), then remove
/// the marker LAST. Nothing is deleted.
pub fn migrate_to_per_user() -> Result<String, String> {
    if mode() != StorageMode::Portable {
        return Err("Not in portable mode.".into());
    }
    let exe = exe_dir();
    let root = os_root().ok_or("No per-user folder resolvable on this system.")?;
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let mut copied = copy_identity(&exe.join("config.json"), &root.join("config.json"))?;
    for d in MIGRATE_DIRS {
        copied += copy_tree(&exe.join(d), &root.join(d)).map_err(|e| e.to_string())?;
    }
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
    Ok(format!(
        "Copied {copied} files to your user folder. The app-side copies remain as a backup. Restart HumanityOS to finish."
    ))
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
        let n = copy_tree(&src, &dst).unwrap();
        assert_eq!(n, 3);
        assert_eq!(std::fs::read_to_string(dst.join("a/b/deep.txt")).unwrap(), "333");
        // Source untouched (copy, not move).
        assert!(src.join("top.txt").exists());
        // Missing source is Ok(0), not an error.
        assert_eq!(copy_tree(&src.join("nope"), &dst).unwrap(), 0);
    }

    #[test]
    fn copy_identity_backs_up_the_destination_before_overwriting() {
        let d = tmp("ci");
        let src = d.join("src_config.json");
        let dst = d.join("config.json");
        std::fs::write(&src, "live-identity").unwrap();
        std::fs::write(&dst, "old-identity").unwrap();
        assert_eq!(copy_identity(&src, &dst).unwrap(), 1);
        assert_eq!(std::fs::read_to_string(&dst).unwrap(), "live-identity");
        // The pre-existing destination copy survives under a backup name.
        let backup = d.join("config.json-backup");
        assert_eq!(std::fs::read_to_string(&backup).unwrap(), "old-identity");
        // Missing source = Ok(0), destination untouched.
        assert_eq!(copy_identity(&d.join("nope.json"), &dst).unwrap(), 0);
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

}
