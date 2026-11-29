//! The phone app updates itself (2026-11-27; docs/design/platforms.md, rung A2 "The app updates
//! itself"; android/README.md, "Updating").
//!
//! The operator asked on 2026-11-22 how to update the phone app. Until then a person found the new
//! APK on the release page, downloaded it and opened it, and Android offered Update because both
//! were signed with the project's key. Now the app makes the desktop's check (the parent module:
//! the same release feed, the same "Look for updates" setting, at start and once an hour), looks
//! for the release's APK and its checksum ([`apk_assets`]), offers it on a line at the bottom of
//! every page (gui/bottom_strip/update_offer.rs), downloads it inside the app with its progress
//! ([`download_apk`]), checks it against the SHA-256 checksum the release workflow publishes beside
//! it, and hands it to Android's installer ([`install`], android/java/.../UpdateInstall.java). A
//! release without an APK (an asset release, or one whose APK is not attached yet) offers nothing;
//! neither does one whose APK has no checksum beside it.
//!
//! BY ITSELF (2026-11-28; docs/reference/findings/2026-11-28-android-self-update.md). The operator
//! asked that day what it would take to stop downloading the APK by hand every time. The hand-off is
//! a PackageInstaller session now, and in Settings, Updates "Install by itself" is the default (the
//! parent module's [`super::InstallMode`]; the operator that day: "I feel like auto-update should be
//! default on to protect users."; "Ask me first" is the choice a person can switch to): the app
//! downloads a new version on its own when it finds one on an unmetered network such as Wi-Fi, or on
//! mobile data too when the person chose that (the operator, the same day: "Default to install by
//! itself, with the option to auto download on wifi, and for people with unlimited data they can have
//! it auto-update on mobile data."; each update is the whole app again, about 170 MB), and hands it to
//! Android without a question once the person has been away from the app a minute, or at once with
//! the screen off, never while they type or hold words not yet sent ([`metered`], [`screen_on`]).
//! Android allows that on Android 12 and later only, only with "Install unknown apps" on for
//! HumanityOS, and may still ask; each of those comes back as a reason to ask the person instead
//! ([`Handoff::NeedsPerson`], [`Answer::Confirm`]), which the line says as Android's rule. An install
//! without asking also needs the release check below to pass ([`vet`]), and is streamed
//! into Android's session ([`stage`]) and handed over ([`commit`]) in two steps, so a person who came
//! back meanwhile keeps their app ([`abandon`]).
//!
//! WHAT PROTECTS WHAT (written out in docs/design/platforms.md):
//! - **The checksum** (`HumanityOS-android-arm64.apk.sha256`, made by android/build-apk.sh, checked
//!   here before Android sees the file): a download cut short, damaged on the way, or swapped for
//!   another file while the checksum stayed is refused and deleted ([`Refusal::Mismatch`]). It is
//!   published by the same workflow on the same release as the APK, so it does NOT protect against
//!   someone who can publish releases: they can replace both.
//! - **Android's same-key rule** (Android's own check, not ours): an update installs over the app
//!   only when it is signed with the same key as the app installed. The key is kept as two of the
//!   repository's secrets, which the Android workflow signs with, so someone who takes over the
//!   account that publishes releases could build a signed APK through the workflow.
//! - **The signed release manifest** ([`vet`], 2026-11-28): read before any install, asked or not,
//!   and before downloading one on its own. When the release's manifest, signed off GitHub with the
//!   project's release keys (Ed25519 and Dilithium3, both must verify; the desktop updater's own
//!   check, humanity_protocol::release_signature), lists the APK, UpdateInstall.java takes only the
//!   bytes with the hash it names in either mode, and other bytes are refused and deleted, never
//!   offered. A release with no manifest, or whose manifest does not list the APK, is installed only
//!   by asking, and the line says which; a manifest that does not check out is refused. The manifest
//!   records whatever APK is on the release when it is made and signed, so it stops a file swapped on
//!   the release (or anywhere on the way) AFTER that; an APK already replaced before the manifest was
//!   made is signed along with it.
//! - **HTTPS** to GitHub carries the feed, the checksum, the manifest and the APK.
//!
//! WHERE THE FILE WAITS: the app's own files folder (HOME, src/android.rs), in [`UPDATE_FOLDER`],
//! named for its version ([`file_name`]). It is downloaded to a `.part` file and renamed only once
//! its checksum matched, so a file with the final name is always a checked one. A start deletes
//! half-downloaded files and every update not newer than the version running ([`stale`]); a newer
//! one stays, so a person who went to Android's settings to allow installs (Android may close the
//! app meanwhile) comes back to Install, not to a second download. Beside it, [`HANDED_NAME`] notes
//! the version handed to Android, so the next start can say "Updated to" ([`take_updated`]): Android
//! ends the app to replace it and does not open it again.

use std::io::Read;
use std::path::{Path, PathBuf};

use super::ReleaseAsset;

/// The release's APK, as .github/workflows/build-android.yml publishes it.
pub const APK_NAME: &str = "HumanityOS-android-arm64.apk";
/// Its SHA-256 checksum, published beside it (android/build-apk.sh: `sha256sum`'s line, "<hex>  <name>").
pub const APK_SUM_NAME: &str = "HumanityOS-android-arm64.apk.sha256";
/// The folder inside the app's own files folder where a downloaded update waits
/// (UpdateInstall.java's `FOLDER`; a test below checks they agree).
pub const UPDATE_FOLDER: &str = "updates";
/// The note, in the updates folder, of the version last handed to Android ([`mark_handed`]).
pub const HANDED_NAME: &str = "handed-to-android.txt";
/// The most a checksum file is read: it is one line, so anything longer is not the checksum.
const SUM_MAX_BYTES: u64 = 4096;

/// UpdateInstall.java's answers when an install by itself needs the person (a test checks the Java
/// writes the same words): they have not allowed HumanityOS to install apps, or this Android (11
/// or older) has no install without asking.
pub const NEEDS_ALLOW: &str = "needs-person:allow";
pub const NEEDS_NEWER_ANDROID: &str = "needs-person:android";
/// UpdateInstall.java's answer when the bytes it streamed are not the ones the release's signed
/// manifest names (in either mode, whenever such a manifest lists the APK), followed by the SHA-256
/// they have: a refusal ([`Refusal::NotSigned`]), never a reason to ask instead.
pub const NOT_SIGNED: &str = "refused:not-signed:";

/// The APK and its checksum in a release's assets, by their exact names; `None` when either is
/// missing: a desktop-only release, an asset release (instrument packs, model packs), or one whose
/// APK is not attached yet.
pub fn apk_assets(assets: &[ReleaseAsset]) -> Option<(&ReleaseAsset, &ReleaseAsset)> {
    let apk = assets.iter().find(|a| a.name == APK_NAME)?;
    let sum = assets.iter().find(|a| a.name == APK_SUM_NAME)?;
    Some((apk, sum))
}

/// The SHA-256 a checksum file names for the APK, in lowercase hex. `sha256sum` writes one line,
/// "<64 hex digits>  <file name>" (a `*` before the name in binary mode); a name other than the
/// APK's, a short or non-hex digest, or more than that one line is not this APK's checksum.
pub fn parse_checksum(text: &str) -> Option<String> {
    let mut words = text.split_whitespace();
    let hex = words.next()?.to_ascii_lowercase();
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    if let Some(name) = words.next() {
        if name.trim_start_matches('*') != APK_NAME {
            return None;
        }
    }
    if words.next().is_some() {
        return None;
    }
    Some(hex)
}

/// The file a downloaded update of `version` is kept as: `HumanityOS-0.1580.0.apk`. Only letters,
/// digits, dots and dashes of the version are kept, the shape UpdateInstall.java's `safeName` takes.
pub fn file_name(version: &str) -> String {
    let v: String = version.trim_start_matches('v').chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-').collect();
    format!("HumanityOS-{v}.apk")
}

/// The version a kept update is of, from its file name ([`file_name`]).
fn version_of(file: &str) -> Option<&str> {
    file.strip_prefix("HumanityOS-")?.strip_suffix(".apk")
}

/// Which of the files in the updates folder to delete when version `running` starts: each
/// half-downloaded one (`.part`), and each update not newer than `running` (installed already, or
/// older). A newer one stays: it was downloaded and checked, and waits for Install.
pub fn stale(names: &[String], running: &str) -> Vec<String> {
    names
        .iter()
        .filter(|n| n.ends_with(".part") || version_of(n).is_some_and(|v| !super::is_newer(v, running)))
        .cloned()
        .collect()
}

/// The updates folder, on a phone: the app's own files folder (HOME, src/android.rs) and
/// [`UPDATE_FOLDER`]. `None` on a desktop, which updates by replacing its exe instead.
pub fn folder() -> Option<PathBuf> {
    if cfg!(target_os = "android") {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join(UPDATE_FOLDER))
    } else {
        None
    }
}

/// The checked download of `version`, when it is waiting in the updates folder.
pub fn downloaded(version: &str) -> Option<PathBuf> {
    let path = folder()?.join(file_name(version));
    path.is_file().then_some(path)
}

/// Delete what [`stale`] names in the updates folder (a start calls it, `Updater::cleanup_old_versions`).
pub fn clean_up(running: &str) {
    let Some(dir) = folder() else { return };
    let Ok(entries) = std::fs::read_dir(&dir) else { return };
    let names: Vec<String> = entries.flatten().filter_map(|e| e.file_name().into_string().ok()).collect();
    for name in stale(&names, running) {
        match std::fs::remove_file(dir.join(&name)) {
            Ok(()) => log::info!("Updater: removed the old update file {name}"),
            Err(e) => log::warn!("Updater: could not remove the old update file {name}: {e}"),
        }
    }
}

/// Note that `version` is being handed to Android ([`HANDED_NAME`]), before the hand-off: if Android
/// installs it, it ends the app on the way, and the next start reads this ([`take_updated`]).
pub fn mark_handed(version: &str) {
    let Some(dir) = folder() else { return };
    if let Err(e) = std::fs::write(dir.join(HANDED_NAME), version.trim_start_matches('v')) {
        log::warn!("Updater: could not note the update handed to Android: {e}");
    }
}

/// Forget the note: Android said no, or failed.
pub fn unmark_handed() {
    if let Some(dir) = folder() {
        let _ = std::fs::remove_file(dir.join(HANDED_NAME));
    }
}

/// At start: the version this start was updated to, when the last hand-off to Android installed
/// it (the note names the version now running). The note is deleted either way, so it is said once.
pub fn take_updated(running: &str) -> Option<String> {
    let path = folder()?.join(HANDED_NAME);
    let text = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    updated_to(&text, running)
}

/// [`take_updated`]'s rule: the note names the version running (not an older one, the hand-off
/// that did not install, and not a newer one installed by hand meanwhile).
pub fn updated_to(note: &str, running: &str) -> Option<String> {
    let noted = note.trim().trim_start_matches('v');
    (!noted.is_empty() && noted == running.trim_start_matches('v')).then(|| noted.to_string())
}

/// Why the phone's update stopped. Each says a sentence of its own by key ([`Refusal::words_key`]);
/// [`Refusal::detail`] is the technical part, shown small under it and logged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The checksum file could not be fetched, or does not hold this APK's checksum.
    NoChecksum(String),
    /// The download itself failed: the network, or writing the file.
    Download(String),
    /// The downloaded bytes do not match the published checksum. The file was deleted.
    Mismatch { expected: String, got: String },
    /// Not on a phone: a desktop updates by replacing its exe.
    NotAPhone,
    /// The checked download is no longer in the updates folder.
    Missing(String),
    /// Android's installer did not take the update.
    Installer(String),
    /// The download is not the release that was signed: the release's signed manifest lists the APK
    /// with another SHA-256 (seen as it streamed into Android's session). The file is deleted and
    /// nothing is offered to install (2026-11-28, the batch critic's second review).
    NotSigned(String),
    /// The release's signed manifest does not check out (a signature that does not verify, another
    /// version, not a manifest): the update is refused and its file deleted ([`Vetted::Refused`]).
    RecordInvalid(String),
    /// A download by itself stopped because the phone moved onto mobile data; it starts again from
    /// the beginning on Wi-Fi ([`download_apk`]'s `keep_going`; resuming part-way is later work).
    OnMobileData,
}

/// The sentence of a download by itself stopped for mobile data ([`Refusal::OnMobileData`]): the
/// updater turns it back into an offer waiting for Wi-Fi rather than a stopped download.
pub const PAUSED_KEY: &str = "app_update.paused_mobile_data";

impl Refusal {
    /// The sentence the person reads (data/i18n/en.json `app_update.*`).
    pub fn words_key(&self) -> &'static str {
        match self {
            Refusal::NoChecksum(_) => "app_update.no_checksum",
            Refusal::Download(_) => "app_update.failed_download",
            Refusal::Mismatch { .. } => "app_update.checksum_mismatch",
            Refusal::NotAPhone => "app_update.phone_only",
            Refusal::Missing(_) => "app_update.download_gone",
            Refusal::Installer(_) => "app_update.install_failed",
            Refusal::NotSigned(_) => "app_update.not_signed_release",
            Refusal::RecordInvalid(_) => "app_update.release_record_invalid",
            Refusal::OnMobileData => PAUSED_KEY,
        }
    }

    /// The technical part, for the log and the small line under the sentence.
    pub fn detail(&self) -> String {
        match self {
            Refusal::NoChecksum(d) | Refusal::Download(d) | Refusal::Missing(d) | Refusal::Installer(d) | Refusal::NotSigned(d) | Refusal::RecordInvalid(d) => {
                d.clone()
            }
            Refusal::Mismatch { expected, got } => format!("SHA-256 published {expected}, downloaded {got}"),
            Refusal::NotAPhone | Refusal::OnMobileData => String::new(),
        }
    }
}

/// Delete the downloaded file of `version`: it is not the release that was signed.
pub fn discard(version: &str) {
    if let Some(path) = downloaded(version) {
        match std::fs::remove_file(&path) {
            Ok(()) => log::warn!("Updater: deleted {}: it is not the release that was signed", path.display()),
            Err(e) => log::warn!("Updater: could not delete {}: {e}", path.display()),
        }
    }
}

/// Download the APK at `apk_url` into `folder` as the update of `version`, checked against the
/// checksum at `sum_url`: the checksum first (a release whose checksum cannot be read is not
/// downloaded at all), then the APK into a `.part` file, hashed as it streams, `progress` told the
/// share done (0 to 1) as it goes and answering whether to go on: a download by itself that the phone
/// moved onto mobile data says stop ([`Refusal::OnMobileData`]; it starts again from the beginning on
/// Wi-Fi). On a match the file is renamed to its final name and its path returned; on a mismatch, a
/// stop, or any failure, nothing is left behind.
pub fn download_apk(apk_url: &str, sum_url: &str, folder: &Path, version: &str, progress: &mut dyn FnMut(f32) -> bool) -> Result<PathBuf, Refusal> {
    let response = ureq::get(sum_url)
        .set("User-Agent", "HumanityOS-Updater")
        .call()
        .map_err(|e| Refusal::NoChecksum(format!("{sum_url}: {e}")))?;
    let mut text = String::new();
    response
        .into_reader()
        .take(SUM_MAX_BYTES)
        .read_to_string(&mut text)
        .map_err(|e| Refusal::NoChecksum(format!("{sum_url}: {e}")))?;
    let expected = parse_checksum(&text).ok_or_else(|| {
        let start: String = text.chars().take(80).collect();
        Refusal::NoChecksum(format!("{APK_SUM_NAME} does not hold the APK's SHA-256: {start:?}"))
    })?;

    std::fs::create_dir_all(folder).map_err(|e| Refusal::Download(format!("{}: {e}", folder.display())))?;
    let name = file_name(version);
    let done = folder.join(&name);
    let part = folder.join(format!("{name}.part"));
    let _ = std::fs::remove_file(&done);
    let _ = std::fs::remove_file(&part);
    let got = match super::stream_to_file(apk_url, &part, progress) {
        Ok(hex) => hex,
        Err(e) => {
            let _ = std::fs::remove_file(&part);
            return Err(if e == super::STREAM_STOPPED { Refusal::OnMobileData } else { Refusal::Download(e) });
        }
    };
    if got != expected {
        let _ = std::fs::remove_file(&part);
        log::warn!("Updater: the phone app's download of {version} did not match its checksum (published {expected}, downloaded {got}); deleted");
        return Err(Refusal::Mismatch { expected, got });
    }
    if let Err(e) = std::fs::rename(&part, &done) {
        let _ = std::fs::remove_file(&part);
        return Err(Refusal::Download(format!("{}: {e}", done.display())));
    }
    log::info!("Updater: the phone app's update {version} is downloaded and matches its checksum ({expected})");
    Ok(done)
}

/// What the release's signed manifest says about the APK of a version ([`vet`]), the desktop
/// updater's own check reused (humanity_protocol::release_signature, the check its download makes
/// before it replaces the exe: both signatures over the manifest verify against the release keys
/// compiled into this build, the manifest is of this version).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Vetted {
    /// A valid signed manifest of this version lists the APK with this SHA-256: the only bytes
    /// Android is handed, whether it asks the person or not (UpdateInstall.java refuses any others).
    Signed(String),
    /// The release carries no signed manifest: the APK can only be installed by asking, and the line
    /// says why.
    NoManifest,
    /// A valid signed manifest of this version that does not list the APK: by asking only, saying so.
    NotListed,
    /// A manifest that does not check out (a signature that does not verify, another version, not a
    /// manifest, a build without release keys): the update is refused, never installed.
    Refused(String),
    /// The manifest could not be fetched just now: checked again later; nothing is installed on a
    /// guess, by itself or by asking.
    Unreachable(String),
}

/// [`Vetted`] for a version's manifest and signature against the release keys compiled into this
/// build ([`vet_with`]).
pub fn vet_bytes(manifest: &[u8], signature: &[u8], version: &str) -> Vetted {
    vet_with(manifest, signature, version, &humanity_protocol::release_signature::embedded_pubkeys())
}

/// [`vet_bytes`] against an explicit key set, so a test can sign with keys of its own. The
/// signatures are verified first, so "does not list the APK" is only ever said of a manifest that
/// is the project's own.
pub fn vet_with(manifest: &[u8], signature: &[u8], version: &str, keys: &humanity_protocol::release_signature::SigningPubkeys) -> Vetted {
    use humanity_protocol::release_signature::{verify_manifest_bytes_with, verify_release_artifact_with, ManifestSignature, ReleaseManifest};
    if !keys.is_provisioned() {
        return Vetted::Refused("this build carries no release keys to check a release with".into());
    }
    let sig: ManifestSignature = match serde_json::from_slice(signature) {
        Ok(sig) => sig,
        Err(e) => return Vetted::Refused(format!("malformed signature file: {e}")),
    };
    if let Err(e) = verify_manifest_bytes_with(manifest, &sig, keys) {
        return Vetted::Refused(e);
    }
    let listed: ReleaseManifest = match serde_json::from_slice(manifest) {
        Ok(m) => m,
        Err(e) => return Vetted::Refused(format!("malformed manifest: {e}")),
    };
    // Its version before what it lists (the batch critic's third look, 2026-11-28): another
    // release's real signed pair copied onto this one says nothing about this release, so it is
    // refused, not read as "does not list the APK" (which would install by asking).
    if listed.version.trim_start_matches('v') != version.trim_start_matches('v') {
        return Vetted::Refused(format!("manifest version '{}' does not match the release being installed '{version}'", listed.version));
    }
    let Some(sha256) = listed.artifacts.iter().find(|a| a.name == APK_NAME).map(|a| a.sha256.to_ascii_lowercase()) else {
        return Vetted::NotListed;
    };
    // The desktop's own check of the artifact, version and hash included.
    match verify_release_artifact_with(manifest, signature, APK_NAME, version.trim_start_matches('v'), &sha256, keys) {
        Ok(()) => Vetted::Signed(sha256),
        Err(e) => Vetted::Refused(e),
    }
}

/// [`Vetted`] for the release `version`, from its published manifest and signature (`None` when the
/// release carries none). Before an update downloads by itself, and before any installs.
pub fn vet(version: &str, manifest_url: Option<&str>, sig_url: Option<&str>) -> Vetted {
    let (Some(manifest_url), Some(sig_url)) = (manifest_url, sig_url) else {
        return Vetted::NoManifest;
    };
    let manifest = match super::http_get_bytes(manifest_url) {
        Ok(bytes) => bytes,
        Err(e) => return Vetted::Unreachable(format!("the release manifest: {e}")),
    };
    let signature = match super::http_get_bytes(sig_url) {
        Ok(bytes) => bytes,
        Err(e) => return Vetted::Unreachable(format!("the release signature: {e}")),
    };
    vet_bytes(&manifest, &signature, version)
}

/// What became of streaming an update into Android's session ([`stage`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Handoff {
    /// The update is in a session, waiting for [`commit`] (or [`abandon`], when the person came back
    /// before an install by itself was handed over).
    Staged,
    /// An install by itself cannot go on without the person; the sentence saying why
    /// (data/i18n/en.json) and the technical detail: they have not allowed HumanityOS to install apps,
    /// this Android is older than 12 (Android's rule), or the file is not the one the signed release
    /// manifest names.
    NeedsPerson { key: &'static str, detail: String },
}

/// Read UpdateInstall.java's answer to `stage`: "" staged, a [`NEEDS_ALLOW`],
/// [`NEEDS_NEWER_ANDROID`] or [`NOT_SIGNED`] word, anything else why it did not.
pub fn parse_handoff(java: &str) -> Result<Handoff, Refusal> {
    let needs = |key: &'static str, detail: String| Ok(Handoff::NeedsPerson { key, detail });
    // Bytes the valid signed manifest contradicts: a refusal, in either mode (the batch critic's
    // second review, 2026-11-28: falling back to asking would have Android install, on one generic
    // confirmation, a file swapped after the manifest was made).
    if let Some(got) = java.strip_prefix(NOT_SIGNED) {
        return Err(Refusal::NotSigned(format!("the downloaded file's SHA-256 is {got}, not the one the release's signed manifest names")));
    }
    match java {
        "" => Ok(Handoff::Staged),
        NEEDS_ALLOW => needs("app_update.fallback_allow", String::new()),
        NEEDS_NEWER_ANDROID => needs("app_update.fallback_android", String::new()),
        why => Err(Refusal::Installer(why.to_string())),
    }
}

/// Android's answer about a session it was handed ([`take_answer`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// An install by itself that Android wanted the person for: dropped, so the app asks them.
    Confirm,
    /// The person said no in Android's window.
    Declined,
    /// Android did not install it: the sentence saying why, and Android's own message.
    Failed { key: &'static str, detail: String },
}

/// The failure words UpdateInstall.java's `failureWord` writes, and the sentence each says.
pub const FAILURE_WORDS: [(&str, &str); 6] = [
    ("storage", "app_update.failed_storage"),
    ("conflict", "app_update.failed_conflict"),
    ("incompatible", "app_update.failed_incompatible"),
    ("blocked", "app_update.failed_blocked"),
    ("invalid", "app_update.failed_invalid"),
    ("other", "app_update.install_failed"),
];

/// Read `UpdateInstall.take`'s answer: "confirm", "declined", or "failed" then a word for why and
/// Android's message. `None` for anything else (logged): an answer the app does not know says nothing
/// rather than something wrong.
pub fn parse_answer(parts: &[String]) -> Option<Answer> {
    match parts.first().map(String::as_str) {
        Some("confirm") => Some(Answer::Confirm),
        Some("declined") => Some(Answer::Declined),
        Some("failed") => {
            let word = parts.get(1).map(String::as_str).unwrap_or("other");
            let key = FAILURE_WORDS.iter().find(|(w, _)| *w == word).map_or("app_update.install_failed", |(_, k)| *k);
            Some(Answer::Failed { key, detail: parts.get(2).cloned().unwrap_or_default() })
        }
        _ => {
            log::warn!("Updater: an answer from Android's installer the app does not know: {parts:?}");
            None
        }
    }
}

/// What the updater asks of Android, as functions, so a test hands in its own and no test needs a
/// phone ([`ANDROID`] is the real one).
#[derive(Clone, Copy)]
pub struct Android {
    /// Stream the checked download of a version into a session: by itself (with the signed hash) or
    /// asking ([`stage`]).
    pub stage: fn(&str, bool, &str) -> Result<Handoff, Refusal>,
    /// Hand the staged session to Android ([`commit`]).
    pub commit: fn() -> Result<(), Refusal>,
    /// Drop the staged session ([`abandon`]).
    pub abandon: fn(),
    /// Android's answer about a session, when one waits ([`take_answer`]).
    pub answer: fn() -> Option<Answer>,
    /// Whether the network is metered ([`metered`]).
    pub metered: fn() -> bool,
    /// Whether the screen is on ([`screen_on`]).
    pub screen_on: fn() -> bool,
    /// Tell the person, by a notice, that staying connected stops while the app updates itself
    /// ([`tell_updating`]).
    pub tell_updating: fn(&str),
    /// Drop every session of the app's own left from an earlier run ([`clear`]).
    pub clear: fn(),
    /// Fetch and check the release's signed manifest ([`vet`]); a test hands in a verdict of its own.
    pub vet: fn(&str, Option<&str>, Option<&str>) -> Vetted,
}

/// The real calls into the app's Java.
pub const ANDROID: Android = Android { stage, commit, abandon, answer: take_answer, metered, screen_on, tell_updating, clear, vet };

/// Stream the checked download of `version` into Android's session (UpdateInstall.java), without
/// committing it: `by_itself` without a question, where Android allows it, taking only the bytes
/// whose SHA-256 is `sha256` (the signed manifest's); asking the person, `sha256` empty. Streams the
/// APK, so it runs on a thread of its own (src/updater.rs).
pub fn stage(version: &str, by_itself: bool, sha256: &str) -> Result<Handoff, Refusal> {
    let dir = folder().ok_or(Refusal::NotAPhone)?;
    let name = file_name(version);
    if !dir.join(&name).is_file() {
        return Err(Refusal::Missing(name));
    }
    parse_handoff(&android::stage(&name, by_itself, sha256).map_err(Refusal::Installer)?)
}

/// Hand the staged session to Android: it asks the person, or (by itself) installs, ending the app to
/// do so. Its answer, when it has one, comes later ([`take_answer`]).
pub fn commit() -> Result<(), Refusal> {
    match android::commit().map_err(Refusal::Installer)?.as_str() {
        "" => Ok(()),
        why => Err(Refusal::Installer(why.to_string())),
    }
}

/// At start: drop the install sessions of the app's own left from an earlier run that were streamed
/// and never handed over (a hand-off that failed, or the app ended between streaming and handing
/// over). None can install, but each holds a whole APK, about 170 MB, until dropped (2026-11-28, the
/// batch critic's second review). A session already handed over is left alone, since it may be
/// waiting for the person's confirmation (the third look; UpdateInstall.java `clear`, Android 10 and
/// later, which can tell them apart).
pub fn clear() {
    if let Err(e) = android::clear() {
        log::warn!("Updater: could not drop the update sessions left from an earlier run: {e}");
    }
}

/// Drop the staged session: the person came back before an install by itself was handed over.
pub fn abandon() {
    if let Err(e) = android::abandon() {
        log::warn!("Updater: could not drop the staged update: {e}");
    }
}

/// Android's answer about the session, when one waits ([`parse_answer`]).
pub fn take_answer() -> Option<Answer> {
    parse_answer(&android::take()?)
}

/// Whether the network in use is metered (mobile data). A phone that cannot tell counts as metered:
/// a large download is not started on a guess.
pub fn metered() -> bool {
    android::metered().unwrap_or_else(|e| {
        log::warn!("Updater: could not tell whether the network is metered ({e}); taking it for mobile data");
        true
    })
}

/// Whether the screen is on. A phone that cannot tell counts as on (the install waits its minute).
pub fn screen_on() -> bool {
    android::screen_on().unwrap_or(true)
}

/// A notice that HumanityOS is updating itself and staying connected stops until it is opened again
/// (2026-11-28, the batch critic: Android ends the app, and its stay-connected service with it, to
/// replace it; restarting the service alone would keep a process with no connection in it, since the
/// chat connection is the app's own and runs only with the app). Posted just before an install by
/// itself is handed over, while Stay connected is on.
pub fn tell_updating(version: &str) {
    if let Err(e) = android::notice_updating(version) {
        log::warn!("Updater: the notice that staying connected stops was not posted: {e}");
    }
}

/// The app's Java, on a phone.
#[cfg(target_os = "android")]
mod android {
    use humanity_core::platform::android_jni as jni;

    pub fn stage(name: &str, by_itself: bool, sha256: &str) -> Result<String, String> {
        jni::update_stage(name, by_itself, sha256)
    }

    pub fn commit() -> Result<String, String> {
        jni::update_commit()
    }

    pub fn abandon() -> Result<(), String> {
        jni::update_abandon()
    }

    pub fn clear() -> Result<(), String> {
        jni::update_clear()
    }

    pub fn take() -> Option<Vec<String>> {
        match jni::update_take() {
            Ok(answer) => answer,
            Err(e) => {
                log::warn!("Updater: could not read Android's answer about the update: {e}");
                None
            }
        }
    }

    pub fn metered() -> Result<bool, String> {
        jni::network_metered()
    }

    pub fn screen_on() -> Result<bool, String> {
        jni::screen_on()
    }

    pub fn notice_updating(version: &str) -> Result<(), String> {
        use humanity_core::i18n::{t, tf};
        let title = tf("app_update.notice_title", &[("version", &version)]);
        jni::notice_show(&jni::NoticeWords {
            channel: t("notifications.android_channel_connection"),
            tag: "hos-update",
            title: &title,
            body: t("app_update.notice_body"),
            lock_screen_line: false,
            public_title: "HumanityOS",
            public_body: t("app_update.notice_body"),
        })
    }
}

/// Off a phone there is no Java to call: a desktop updates by replacing its exe.
#[cfg(not(target_os = "android"))]
mod android {
    const NOT_A_PHONE: &str = "only the phone app hands an update to Android's installer";

    pub fn stage(_name: &str, _by_itself: bool, _sha256: &str) -> Result<String, String> {
        Err(NOT_A_PHONE.into())
    }

    pub fn commit() -> Result<String, String> {
        Err(NOT_A_PHONE.into())
    }

    pub fn abandon() -> Result<(), String> {
        Ok(())
    }

    pub fn clear() -> Result<(), String> {
        Ok(())
    }

    pub fn take() -> Option<Vec<String>> {
        None
    }

    pub fn metered() -> Result<bool, String> {
        Err(NOT_A_PHONE.into())
    }

    pub fn screen_on() -> Result<bool, String> {
        Err(NOT_A_PHONE.into())
    }

    pub fn notice_updating(_version: &str) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "phone_tests.rs"]
mod tests;
