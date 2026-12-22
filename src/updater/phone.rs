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
//! - **The update APK's certificate, for a smaller update's files** (2026-12-04, BUG-460;
//!   super::data_sync `Vouch`): a release with no signed manifest still updates by the smaller route.
//!   The update APK carries the data manifest, and before a single file is fetched on its word,
//!   [`inspect`] (UpdateInstall.java) has Android's own APK verifier confirm it is signed with the
//!   installed app's certificate, is this app and is this version. That is the same rule, by the same
//!   key, that the whole APK of such a release rests on, and the whole APK carries those very files;
//!   so it adds no trust the whole-APK route did not already have, and each file is checked against
//!   the manifest's hash before it is kept. Android still asks the person before installing such a
//!   release, and only the signed manifest below lets an update install without asking.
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
/// UpdateInstall.java's answers to `inspect` (2026-12-04, BUG-460; a test checks the Java writes the same
/// words): the update APK is signed with the installed app's certificate (then its version and the data
/// manifest it carries follow), or with another key; anything else is "failed" and why.
pub const SAME_KEY: &str = "same-key";
pub const OTHER_KEY: &str = "other-key";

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
    parse_checksum_of(text, APK_NAME)
}

/// [`parse_checksum`] for the file `name` (the update APK's checksum names the update APK,
/// super::data_sync::UPDATE_APK_SUM_NAME).
pub fn parse_checksum_of(text: &str, name: &str) -> Option<String> {
    let mut words = text.split_whitespace();
    let hex = words.next()?.to_ascii_lowercase();
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    if let Some(named) = words.next() {
        if named.trim_start_matches('*') != name {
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

/// The file the update APK of `version` (the program alone, super::data_sync) is kept as:
/// `HumanityOS-0.1580.0.update.apk`, a name UpdateInstall.java's `safeName` takes too.
pub fn update_file_name(version: &str) -> String {
    file_name(version).replace(".apk", ".update.apk")
}

/// The version a kept update is of, from its file name ([`file_name`], [`update_file_name`]).
fn version_of(file: &str) -> Option<&str> {
    let v = file.strip_prefix("HumanityOS-")?.strip_suffix(".apk")?;
    Some(v.strip_suffix(".update").unwrap_or(v))
}

/// What waits in the updates folder for a version ([`waiting`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waiting {
    /// The whole APK, checked: Install hands it to Android.
    Full,
    /// The update APK (the program alone), checked, with the release's changed files all fetched and
    /// checked beside it: Install hands the APK to Android, and the program's first start moves the
    /// files in (super::data_sync).
    Update,
    /// A release of files only for the program running: nothing to install; its files are moved in at
    /// the next start.
    FilesOnly,
}

/// What waits in the updates folder `dir` for `version`, when the program running is `running`.
pub fn waiting_in(dir: &Path, version: &str, running: &str) -> Option<Waiting> {
    let ready = super::data_sync::ready_of(&super::data_sync::staging_dir(dir, version));
    let v = version.trim_start_matches('v');
    if dir.join(update_file_name(version)).is_file() && ready.as_ref().is_some_and(|r| r.program == v) {
        return Some(Waiting::Update);
    }
    if dir.join(file_name(version)).is_file() {
        return Some(Waiting::Full);
    }
    ready.filter(|r| r.program == running.trim_start_matches('v') && r.version == v).map(|_| Waiting::FilesOnly)
}

/// What waits for `version` in the phone's updates folder ([`waiting_in`]; never on a desktop).
pub fn waiting(version: &str) -> Option<Waiting> {
    waiting_in(&folder()?, version, env!("CARGO_PKG_VERSION"))
}

/// Which of the files in the updates folder to delete when version `running` starts: each update,
/// and each half-downloaded one (`.part`), not newer than `running` (installed already, or older),
/// and a `.part` whose version cannot be read from its name. A newer one stays: a checked download
/// waits for Install, and a half-downloaded one continues where it stopped (2026-11-28, super::fetch;
/// before, a start deleted every half-downloaded file and the download began again from nothing).
pub fn stale(names: &[String], running: &str) -> Vec<String> {
    let not_newer = |v: &str| !super::is_newer(v, running);
    names
        .iter()
        .filter(|n| match super::fetch::part_version(n, "HumanityOS-", ".apk") {
            Some(v) => not_newer(v.strip_suffix(".update").unwrap_or(v)),
            None => n.ends_with(".part") || version_of(n).is_some_and(not_newer),
        })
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
    /// A download by itself stopped because the phone moved onto mobile data; it continues where it
    /// stopped on Wi-Fi ([`download_apk`]'s `progress`; the part is kept, super::fetch).
    OnMobileData,
    /// A file of a smaller update is not the one the signed release's data manifest names (after one
    /// whole fetch), or the data manifest is not the one the signed manifest names: deleted, nothing
    /// installed, and the next try downloads the whole APK instead (super::data_sync).
    FileMismatch(String),
    /// The update APK of the smaller update's own route (super::data_sync `Vouch::UpdateApk`) is not
    /// signed with the installed app's certificate, is another app or another version, or carries no data
    /// manifest that reads (2026-12-04, BUG-460): deleted, nothing fetched on its word, and the next try
    /// downloads the whole APK instead, which Android checks on its own.
    UpdateApkRefused(String),
    /// The release was found held back by the project as it was about to be handed over or
    /// downloaded (super::hold `gate`): nothing is installed.
    Held,
    /// Whether the release was held back could not be read just then: nothing is handed over until it
    /// can be.
    HoldUnreadable(String),
}

/// The sentence of a download by itself stopped for mobile data ([`Refusal::OnMobileData`]): the
/// updater turns it back into an offer waiting for Wi-Fi rather than a stopped download.
pub const PAUSED_KEY: &str = "app_update.paused_mobile_data";

/// The sentence of a download by itself stopped because the charger came out, with "Only while
/// charging" on (2026-11-29): the updater turns it back into an offer waiting for the charger.
pub const UNPLUGGED_KEY: &str = "app_update.paused_unplugged";

/// The sentence of an update APK refused ([`Refusal::UpdateApkRefused`]): like a file mismatch, the
/// updater then takes the whole APK at the next try.
pub const UPDATE_APK_REFUSED_KEY: &str = "app_update.update_apk_refused";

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
            Refusal::FileMismatch(_) => "app_update.file_mismatch",
            Refusal::UpdateApkRefused(_) => UPDATE_APK_REFUSED_KEY,
            Refusal::Held => "app_update.held_no_reason",
            Refusal::HoldUnreadable(_) => "app_update.hold_unreadable",
        }
    }

    /// The technical part, for the log and the small line under the sentence.
    pub fn detail(&self) -> String {
        match self {
            Refusal::NoChecksum(d)
            | Refusal::Download(d)
            | Refusal::Missing(d)
            | Refusal::Installer(d)
            | Refusal::NotSigned(d)
            | Refusal::RecordInvalid(d)
            | Refusal::FileMismatch(d)
            | Refusal::UpdateApkRefused(d)
            | Refusal::HoldUnreadable(d) => {
                d.clone()
            }
            Refusal::Mismatch { expected, got } => humanity_core::i18n::tf("app_update.why.sums", &[("expected", expected), ("got", got)]),
            Refusal::NotAPhone | Refusal::OnMobileData | Refusal::Held => String::new(),
        }
    }
}

/// Delete what was downloaded for `version`: it is not the release that was signed, or it was held
/// back (super::hold).
pub fn discard(version: &str) {
    if let Some(dir) = folder() {
        discard_in(&dir, version);
    }
}

/// [`discard`] in the updates folder `dir`.
pub fn discard_in(dir: &std::path::Path, version: &str) {
    for name in [file_name(version), update_file_name(version)] {
        let path = dir.join(name);
        if path.is_file() {
            match std::fs::remove_file(&path) {
                Ok(()) => log::warn!("Updater: deleted {}: it will not be installed", path.display()),
                Err(e) => log::warn!("Updater: could not delete {}: {e}", path.display()),
            }
        }
    }
    // The smaller update's files fetched for it (super::data_sync), never to be moved in: removed whole,
    // and never while their move has begun (the next start undoes that one).
    super::data_sync::discard_staging(dir, version);
}

/// Download the APK at `apk_url` (`size` bytes, 0 when unknown) into `folder` as the update of
/// `version`, checked against the checksum at `sum_url`: the checksum first (a release whose checksum
/// cannot be read is not downloaded at all), then the APK into a `.part` file, hashed as it streams,
/// `progress` told the share done (0 to 1) as it goes and answering whether to go on: a download by
/// itself that the phone moved onto mobile data says stop ([`Refusal::OnMobileData`]). On a match the
/// file is renamed to its final name and its path returned.
///
/// CONTINUED WHERE IT STOPPED (2026-11-28, super::fetch): a stop, a dropped connection or the app
/// closing keeps the `.part`, and the next download of the same version asks only for the rest. A
/// continued file that does not match its checksum is deleted and fetched whole once (its old bytes may
/// be the fault); a whole file that does not match is refused and deleted ([`Refusal::Mismatch`]).
///
/// FROM GITHUB, THEN THE PROJECT'S SERVERS (2026-11-29): `apk_urls` is GitHub's address and then each
/// server's (super::choices `mirrors`), tried in order with one part (super::fetch `to_part_from`); the
/// checksum always comes from `sum_url`, on the release.
pub fn download_apk(apk_urls: &[String], sum_url: &str, folder: &Path, version: &str, size: u64, progress: &mut dyn FnMut(f32) -> bool) -> Result<PathBuf, Refusal> {
    // A connection that fails is a network drop, retried like any download (2026-11-29, the critic's
    // second look: it read as "no checksum", which nothing retried); an answer that is not the
    // checksum (a 404, a page) is no checksum.
    let response = super::fetch::agent().get(sum_url).header("User-Agent", "HumanityOS-Updater").call().map_err(|e| match e {
        // An answer that is not the file (a 404) is no checksum; no answer at all is a download
        // that did not happen.
        ureq::Error::StatusCode(_) => Refusal::NoChecksum(format!("{sum_url}: {e}")),
        other => Refusal::Download(format!("{sum_url}: {other}")),
    })?;
    let mut text = String::new();
    response
        .into_body().into_reader()
        .take(SUM_MAX_BYTES)
        .read_to_string(&mut text)
        .map_err(|e| Refusal::NoChecksum(format!("{sum_url}: {e}")))?;
    let expected = parse_checksum(&text).ok_or_else(|| {
        let start: String = text.chars().take(80).collect();
        Refusal::NoChecksum(humanity_core::i18n::tf("app_update.why.no_sum", &[("file", &APK_SUM_NAME), ("start", &format!("{start:?}"))]))
    })?;

    std::fs::create_dir_all(folder).map_err(|e| Refusal::Download(format!("{}: {e}", folder.display())))?;
    let name = file_name(version);
    let done = folder.join(&name);
    let part = folder.join(format!("{name}.part"));
    let _ = std::fs::remove_file(&done);
    let mut whole_again = false;
    loop {
        // A stop or a failure keeps the part: the next download of this version continues it.
        let (fetched, _) = super::fetch::to_part_from(apk_urls, &part, size, progress)
            .map_err(|e| if e == super::fetch::STOPPED { Refusal::OnMobileData } else { Refusal::Download(e) })?;
        if fetched.sha256 != expected {
            let _ = std::fs::remove_file(&part);
            if fetched.resumed && !whole_again {
                whole_again = true;
                log::warn!("Updater: the continued download of {version} did not match its checksum (published {expected}, got {}); fetching it whole once", fetched.sha256);
                continue;
            }
            log::warn!("Updater: the phone app's download of {version} did not match its checksum (published {expected}, downloaded {}); deleted", fetched.sha256);
            return Err(Refusal::Mismatch { expected, got: fetched.sha256 });
        }
        if let Err(e) = std::fs::rename(&part, &done) {
            let _ = std::fs::remove_file(&part);
            return Err(Refusal::Download(format!("{}: {e}", done.display())));
        }
        log::info!("Updater: the phone app's update {version} is downloaded and matches its checksum ({expected})");
        return Ok(done);
    }
}

/// What a valid signed manifest of a version vouches for ([`Vetted::Signed`]): the APK's SHA-256, and
/// since 2026-11-28 the smaller update's parts when it lists them (super::data_sync): the update APK
/// (the program alone) and the data manifest (every file with its hash), and the program fingerprint
/// (scripts/lib/program-fingerprint.js).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Signed {
    /// The full APK's SHA-256: the only bytes of it Android is ever handed.
    pub apk: String,
    /// The update APK's SHA-256 and size.
    pub update_apk: Option<(String, u64)>,
    /// The data manifest's name, SHA-256 and size.
    pub data_manifest: Option<(String, String, u64)>,
    /// The release's program fingerprint.
    pub program: Option<String>,
    /// The SHA-256 of the release's signed notes (super::whats_new), when the manifest lists them.
    pub notes: Option<String>,
}

/// A signed manifest that vouches for the APK alone (the tests' shorthand, and manifests before the
/// smaller update's parts).
impl From<&str> for Signed {
    fn from(apk: &str) -> Self {
        Signed { apk: apk.to_string(), ..Default::default() }
    }
}

impl From<String> for Signed {
    fn from(apk: String) -> Self {
        Signed { apk, ..Default::default() }
    }
}

/// What the release's signed manifest says about the APK of a version ([`vet`]), the desktop
/// updater's own check reused (humanity_protocol::release_signature, the check its download makes
/// before it replaces the exe: both signatures over the manifest verify against the release keys
/// compiled into this build, the manifest is of this version).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Vetted {
    /// A valid signed manifest of this version lists the APK with this SHA-256: the only bytes
    /// Android is handed, whether it asks the person or not (UpdateInstall.java refuses any others);
    /// and the smaller update's parts it vouches for ([`Signed`]).
    Signed(Signed),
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
        return Vetted::Refused(humanity_core::i18n::t("app_update.why.no_keys").into());
    }
    let sig: ManifestSignature = match serde_json::from_slice(signature) {
        Ok(sig) => sig,
        Err(e) => return Vetted::Refused(humanity_core::i18n::tf("app_update.why.signature_file_malformed", &[("error", &e)])),
    };
    if let Err(e) = verify_manifest_bytes_with(manifest, &sig, keys) {
        return Vetted::Refused(e);
    }
    let listed: ReleaseManifest = match serde_json::from_slice(manifest) {
        Ok(m) => m,
        Err(e) => return Vetted::Refused(humanity_core::i18n::tf("app_update.why.manifest_file_malformed", &[("error", &e)])),
    };
    // Its version before what it lists (the batch critic's third look, 2026-11-28): another
    // release's real signed pair copied onto this one says nothing about this release, so it is
    // refused, not read as "does not list the APK" (which would install by asking).
    if listed.version.trim_start_matches('v') != version.trim_start_matches('v') {
        return Vetted::Refused(humanity_core::i18n::tf("app_update.why.manifest_version", &[("listed", &listed.version), ("version", &version)]));
    }
    let Some(sha256) = listed.artifacts.iter().find(|a| a.name == APK_NAME).map(|a| a.sha256.to_ascii_lowercase()) else {
        return Vetted::NotListed;
    };
    // The desktop's own check of the artifact, version and hash included.
    if let Err(e) = verify_release_artifact_with(manifest, signature, APK_NAME, version.trim_start_matches('v'), &sha256, keys) {
        return Vetted::Refused(e);
    }
    // The smaller update's parts, when this signed manifest lists them (2026-11-28).
    let entry = |name: &str| listed.artifacts.iter().find(|a| a.name == name).map(|a| (a.sha256.to_ascii_lowercase(), a.size));
    let data_name = super::data_sync::data_manifest_name(version);
    Vetted::Signed(Signed {
        apk: sha256,
        update_apk: entry(super::data_sync::UPDATE_APK_NAME),
        data_manifest: entry(&data_name).map(|(sha, size)| (data_name.clone(), sha, size)),
        program: listed.program.clone(),
        notes: entry(super::whats_new::NOTES_NAME).map(|(sha, _)| sha),
    })
}

/// [`Vetted`] for the release `version`, from its published manifest and signature (`None` when the
/// release carries none). Before an update downloads by itself, and before any installs.
pub fn vet(version: &str, manifest_url: Option<&str>, sig_url: Option<&str>) -> Vetted {
    let (Some(manifest_url), Some(sig_url)) = (manifest_url, sig_url) else {
        return Vetted::NoManifest;
    };
    let manifest = match super::http_get_bytes(manifest_url) {
        Ok(bytes) => bytes,
        Err(e) => return Vetted::Unreachable(humanity_core::i18n::tf("app_update.why.the_manifest", &[("error", &e)])),
    };
    let signature = match super::http_get_bytes(sig_url) {
        Ok(bytes) => bytes,
        Err(e) => return Vetted::Unreachable(humanity_core::i18n::tf("app_update.why.the_signature", &[("error", &e)])),
    };
    vet_bytes(&manifest, &signature, version)
}

/// The data manifest inside the update APK at `path` of the release `version` (2026-12-04, BUG-460;
/// super::data_sync `Vouch::UpdateApk`), read by UpdateInstall.java `inspect` only once Android's own APK
/// verifier found it signed with the installed app's certificate and it is this app: the bytes, when it
/// is also `version` ([`parse_inspect`]). Off a phone there is no Java, and it is refused.
pub fn inspect(path: &Path, version: &str) -> Result<Vec<u8>, Refusal> {
    let name = path.file_name().and_then(|n| n.to_str()).ok_or_else(|| Refusal::UpdateApkRefused(humanity_core::i18n::tf("app_update.why.not_update_file", &[("path", &path.display())])))?;
    let answer = android::inspect(name).map_err(Refusal::UpdateApkRefused)?;
    parse_inspect(&answer.unwrap_or_default(), version)
}

/// Read UpdateInstall.java's answer to `inspect` for the update APK of `version`: [`SAME_KEY`], its
/// version name and the data manifest, gives the manifest's bytes when the version is `version` and the
/// manifest is there; [`OTHER_KEY`] and why, "failed" and why, or anything else is a refusal
/// ([`Refusal::UpdateApkRefused`]: nothing is fetched on its word).
pub fn parse_inspect(parts: &[String], version: &str) -> Result<Vec<u8>, Refusal> {
    let refuse = |why: String| Err(Refusal::UpdateApkRefused(why));
    let part = |i: usize| parts.get(i).map(String::as_str).unwrap_or("");
    match part(0) {
        SAME_KEY if part(1).trim_start_matches('v') != version.trim_start_matches('v') => {
            refuse(humanity_core::i18n::tf("app_update.why.apk_version", &[("got", &format!("{:?}", part(1))), ("version", &version)]))
        }
        SAME_KEY if part(2).is_empty() => refuse(humanity_core::i18n::tf("app_update.why.apk_lacks", &[("file", &super::data_sync::DATA_MANIFEST_IN_APK)])),
        SAME_KEY => Ok(part(2).as_bytes().to_vec()),
        OTHER_KEY => refuse(humanity_core::i18n::tf("app_update.why.apk_key", &[("why", &part(1))])),
        "failed" => refuse(humanity_core::i18n::tf("app_update.why.apk_not_inspected", &[("why", &part(1))])),
        other => refuse(humanity_core::i18n::tf("app_update.why.apk_answer", &[("answer", &format!("{other:?}"))])),
    }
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
        return Err(Refusal::NotSigned(humanity_core::i18n::tf("app_update.why.apk_other_sum", &[("got", &got)])));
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
    /// Plan a release's smaller update (super::data_sync::make_plan; network and the app's files).
    pub plan: fn(&super::data_sync::PlanJob) -> Result<Option<super::data_sync::Plan>, String>,
    /// What waits in the updates folder for a version ([`waiting`]).
    pub waiting: fn(&str) -> Option<Waiting>,
    /// Check a downloaded update APK's certificate and read the data manifest out of it ([`inspect`]).
    pub inspect: super::data_sync::Inspect,
}

/// The real calls into the app's Java (and the phone's own folder and network).
pub const ANDROID: Android =
    Android { stage, commit, abandon, answer: take_answer, metered, screen_on, tell_updating, clear, vet, plan: super::data_sync::make_plan, waiting, inspect };

/// Stream the checked download of `version` into Android's session (UpdateInstall.java), without
/// committing it: `by_itself` without a question, where Android allows it, taking only the bytes
/// whose SHA-256 is `sha256` (the signed manifest's); asking the person, `sha256` empty. Streams the
/// APK, so it runs on a thread of its own (src/updater.rs).
pub fn stage(version: &str, by_itself: bool, sha256: &str) -> Result<Handoff, Refusal> {
    let dir = folder().ok_or(Refusal::NotAPhone)?;
    // The update APK when it waits with its files, else the whole APK ([`waiting_in`]; the updater
    // hands in the signed hash of the same one, Updater::hand_over).
    let name = match waiting_in(&dir, version, env!("CARGO_PKG_VERSION")) {
        Some(Waiting::Update) => update_file_name(version),
        _ => file_name(version),
    };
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

/// Whether the phone is plugged in to charge (2026-11-29, "Only while charging"; src/updater/power.rs
/// for the desktop). A phone that cannot tell counts as not charging, as an unknown network counts
/// as metered: the by-itself step waits, and a person's own Download or Install still goes.
pub fn charging() -> bool {
    android::charging().unwrap_or_else(|e| {
        log::warn!("Updater: could not tell whether the phone is charging ({e}); taking it for not charging");
        false
    })
}

/// The tag of [`tell_updating`]'s notice: the restart receiver's start takes it back once staying
/// connected is running again after the update (src/android.rs, BUG-462).
pub const UPDATING_TAG: &str = "hos-update";

/// A notice that HumanityOS is updating itself and staying connected stops while it does
/// (2026-11-28, the batch critic: Android ends the app, and its stay-connected service with it, to
/// replace it). Since 2026-12-04 (BUG-462) it comes back by itself once the new version is in, when
/// the identity opens without the person (the restart receiver, android/java/.../Boot.java, hears
/// MY_PACKAGE_REPLACED; engine/connection_only.rs), which the notice's words say; otherwise it comes
/// back when the person opens the app. Posted just before an install by itself is handed over,
/// while Stay connected is on.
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

    pub fn inspect(name: &str) -> Result<Option<Vec<String>>, String> {
        jni::update_inspect(name)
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

    pub fn charging() -> Result<bool, String> {
        jni::charging()
    }

    pub fn notice_updating(version: &str) -> Result<(), String> {
        use humanity_core::i18n::{t, tf};
        let title = tf("app_update.notice_title", &[("version", &version)]);
        jni::notice_show(&jni::NoticeWords {
            channel: t("notifications.android_channel_connection"),
            tag: super::UPDATING_TAG,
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
    fn not_a_phone() -> &'static str {
        humanity_core::i18n::t("app_update.why.phone_only")
    }

    pub fn stage(_name: &str, _by_itself: bool, _sha256: &str) -> Result<String, String> {
        Err(not_a_phone().into())
    }

    pub fn commit() -> Result<String, String> {
        Err(not_a_phone().into())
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

    pub fn inspect(_name: &str) -> Result<Option<Vec<String>>, String> {
        Err(not_a_phone().into())
    }

    pub fn metered() -> Result<bool, String> {
        Err(not_a_phone().into())
    }

    pub fn screen_on() -> Result<bool, String> {
        Err(not_a_phone().into())
    }

    pub fn charging() -> Result<bool, String> {
        Err(not_a_phone().into())
    }

    pub fn notice_updating(_version: &str) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "phone_tests.rs"]
mod tests;
