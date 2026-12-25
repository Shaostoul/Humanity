//! Auto-updater: checks GitHub Releases for new versions, notifies user,
//! downloads and replaces binary. Never forces updates.
//!
//! Features:
//! - Check for updates on launch (configurable interval)
//! - Notify via egui toast, never force
//! - "Always latest" (default) or disabled
//! - Version picker: install any previous release
//! - Downloads in background thread, shows progress
//! - Self-replace: renames running exe, swaps in new binary, prompts restart
//!
//! THE PHONE (2026-11-27, [`phone`]): the same check, against the same release feed, with the same
//! setting and the same timing ([`Updater::check_at_start`], [`Updater::poll`]), but it looks for
//! the release's APK and its checksum instead of a desktop binary ([`UpdateTarget`]), downloads and
//! checks it inside the app, and hands it to Android's installer instead of replacing an exe.
//!
//! THE OFFER (2026-11-27): a new version is offered on a line at the bottom of every app page, on a
//! desktop and a phone alike (gui/bottom_strip/update_offer.rs), never in a window that interrupts;
//! Settings > Updates shows the same words (gui/pages/settings/updates.rs). "Look for updates" is
//! kept with the other settings (config.rs `update_channel`) since that day; before, it went back
//! to Always latest at every start.
//!
//! BY ITSELF ON THE PHONE (2026-11-28, [`InstallMode`]; docs/reference/findings/
//! 2026-11-28-android-self-update.md): unless the person chose to be asked (Settings, Updates), the
//! phone app downloads a new version on its own on Wi-Fi (on mobile data too only when the person
//! chose that: each update is the whole app again, about 170 MB) and installs it without Android
//! asking once the person has left the app a minute, or at once with the screen off
//! ([`Updater::left_app`], [`AWAY_BEFORE_INSTALL`]), never while they type or hold words not yet
//! sent, and only if they are still away when it is handed over; Android then ends the app to replace
//! it, and the next start says "Updated to" ([`Updater::updated_to`]). Only a release that passes the
//! desktop's own release check (its signed manifest lists the APK, [`phone::vet`], and
//! Android gets exactly the bytes it names) downloads or installs by itself; any other, and any
//! Android that wants the person anyway, asks them, and the line says why. By itself is the default
//! (the operator, 2026-11-28: "I feel like auto-update should be default on to protect users."; and
//! on downloads: "Default to install by itself, with the option to auto download on wifi, and for
//! people with unlimited data they can have it auto-update on mobile data."); "Ask me first" is the
//! choice a person can switch to.

#[cfg(feature = "native")]
pub mod phone;

/// Downloads that continue where they stopped (2026-11-28): HTTP Range requests into a `.part` file,
/// the whole file hashed, a dropped connection tried again from where it stopped.
#[cfg(feature = "native")]
pub mod fetch;

/// Smaller updates (2026-11-28): only the files that changed, each checked against the signed
/// release's data manifest, then the program alone, or no program at all for a release of files only.
#[cfg(feature = "native")]
pub mod data_sync;

/// Holding back a bad release (2026-11-28): a statement signed with the release keys, read from the
/// release, remembered, obeyed by the desktop and the phone alike.
#[cfg(feature = "native")]
pub mod hold;

/// Whether this device is on its charger (2026-11-29, "Only while charging"): a desktop's operating
/// system, read; the phone asks Android (phone.rs `charging`).
#[cfg(feature = "native")]
pub mod power;

/// The updater's choices that are lists, kept as data (2026-11-29): how often it looks
/// (data/updater/check_every.json).
#[cfg(feature = "native")]
pub mod choices;

/// What's new (2026-11-29): a release's notes kept when it downloads (signed when its signed manifest
/// lists them), shown at the first start of that version.
#[cfg(feature = "native")]
pub mod whats_new;

/// The desktop's update (2026-11-29, BUG-430): the files that changed come with the program, staged
/// and moved in at the next start; Install by itself, never restarting by itself.
#[cfg(feature = "native")]
pub mod desktop;

/// The trial run of a new version before it goes in (2026-12-23).
#[cfg(all(feature = "native", not(target_os = "android")))]
#[path = "updater/trial.rs"]
pub mod trial;

/// A loopback web server that answers ranges, and misbehaves on purpose, for the updater's tests (and the
/// map packs', crate::map_packs).
#[cfg(all(test, feature = "native"))]
pub(crate) mod test_server;

#[cfg(feature = "native")]
use serde::{Deserialize, Deserializer, Serialize};

/// Where the program is and which version of it runs, and "Go back to the version before" (2026-12-23).
#[cfg(feature = "native")]
use humanity_first::{way_back, Place, Record};

#[cfg(feature = "native")]
use std::path::PathBuf;

/// Deserialize a JSON null as an empty string instead of failing.
#[cfg(feature = "native")]
fn deserialize_null_string<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let opt = Option::<String>::deserialize(deserializer)?;
    Ok(opt.unwrap_or_default())
}

/// Update channel preference stored in settings.
#[cfg(feature = "native")]
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum UpdateChannel {
    /// Always download the latest release (default).
    AlwaysLatest,
    /// Never check for updates.
    Disabled,
}

#[cfg(feature = "native")]
impl Default for UpdateChannel {
    fn default() -> Self {
        UpdateChannel::AlwaysLatest
    }
}

/// What the app does with a new version it finds (Settings, Updates; kept on the device as config.json
/// `update_install`): the phone since 2026-11-28, the desktop since 2026-11-29 (`settle_desktop`:
/// it downloads, checks and puts the version in place, which starts the next time HumanityOS opens).
///
/// THE DEFAULT IS BY ITSELF (the operator, 2026-11-28, deciding against the brief's "ask first":
/// "I feel like auto-update should be default on to protect users."): fixes reach a phone without
/// waiting for its person to notice the line. Ask first is the choice a person can switch to.
#[cfg(feature = "native")]
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum InstallMode {
    /// Offer it on the line; Download fetches it. On a phone Install then hands it to Android, which
    /// asks the person to confirm; on a desktop Restart to apply starts it.
    AskFirst,
    /// Download it when found and put it in place. On a phone: hand it to Android without a question
    /// when the person leaves the app (never while they are typing), where Android allows it and the release passes the release
    /// check; otherwise ask, as AskFirst, and say why. The default.
    #[default]
    ByItself,
}

/// The release check of a phone update that would download or install by itself
/// ([`phone::vet`]), for one version.
#[cfg(feature = "native")]
#[derive(Debug, Clone, PartialEq)]
enum ReleaseCheck {
    /// Not made for the version offered or waiting.
    None,
    /// Being made for this version, on a thread.
    Running(String),
    /// Made for this version: what the release's signed manifest says about the APK
    /// ([`phone::Vetted`]; signed with its SHA-256, the only bytes Android is ever handed then).
    Done(String, phone::Vetted),
}

/// The smaller update's plan of one version ([`Updater::plan_ready`], data_sync.rs `make_plan`).
#[cfg(feature = "native")]
#[derive(Debug, Clone, PartialEq)]
enum PlanState {
    /// Not made for the version offered or waiting.
    None,
    /// Being made for this version, on a thread.
    Running(String),
    /// Made for this version: the plan, or `None` when the release offers no smaller update (or it
    /// could not be planned: the whole APK then, as before).
    Done(String, Option<data_sync::Plan>),
}

/// What this build updates itself with: a desktop replaces its exe with the release's binary for
/// its platform; the phone app installs the release's APK through Android's installer ([`phone`]).
#[cfg(feature = "native")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateTarget {
    Desktop,
    Phone,
}

#[cfg(feature = "native")]
impl UpdateTarget {
    /// The phone app on Android, a desktop everywhere else (the phone preview on a desktop included:
    /// it has no APK to install).
    pub fn this_build() -> Self {
        if cfg!(target_os = "android") {
            UpdateTarget::Phone
        } else {
            UpdateTarget::Desktop
        }
    }
}

/// Current state of the updater.
#[cfg(feature = "native")]
#[derive(Debug, Clone, PartialEq)]
pub enum UpdateState {
    /// Haven't checked yet this session.
    Idle,
    /// Currently checking GitHub API.
    Checking,
    /// A new version is available.
    Available {
        version: String,
        download_url: String,
        release_notes: String,
        asset_size: u64,
    },
    /// Currently downloading the update.
    Downloading { version: String, progress: f32 },
    /// Download complete and applied. Restart required. On the phone: downloaded and checked
    /// against its checksum, waiting for Install.
    Ready { version: String },
    /// Already on the latest version.
    UpToDate,
    /// The check went wrong (no network, GitHub's answer unreadable). It is tried again at the
    /// next hourly check.
    Error(String),
    /// A download the person started stopped (2026-11-27): `key` is the sentence they read
    /// (data/i18n/en.json `app_update.*`), `detail` the technical part, shown small and logged.
    /// The update line offers Try again.
    Failed { version: String, key: &'static str, detail: String },
}

/// A release entry from GitHub.
#[cfg(feature = "native")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub tag_name: String,
    #[serde(default, deserialize_with = "deserialize_null_string")]
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_null_string")]
    pub body: String,
    #[serde(default, deserialize_with = "deserialize_null_string")]
    pub published_at: String,
    #[serde(default)]
    pub assets: Vec<ReleaseAsset>,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub draft: bool,
}

#[cfg(feature = "native")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
}

/// Messages sent from background threads back to the main thread.
#[cfg(feature = "native")]
enum UpdateMsg {
    Releases(Vec<ReleaseInfo>),
    DownloadProgress(f32),
    /// Download finished and binary was swapped in. Restart to use. On the phone: downloaded and
    /// checked.
    Applied(String),
    /// The check failed.
    Error(String),
    /// A download failed: the sentence's key and the technical detail ([`UpdateState::Failed`]).
    Failed(&'static str, String),
    /// The phone's release check of a version ([`phone::vet`]).
    Checked(String, phone::Vetted),
    /// What became of streaming a version into Android's session ([`phone::stage`]).
    Handed(String, bool, Result<phone::Handoff, phone::Refusal>),
    /// The smaller update's plan of a version ([`data_sync::make_plan`]).
    Planned(String, Result<Option<data_sync::Plan>, String>),
    /// What reading the holds the release list shows came to ([`hold::fetch`]).
    Holds(Vec<(String, hold::Read)>),
    /// The release list the hourly read of the holds fetched ([`Updater::listed`]).
    Listed(Vec<ReleaseInfo>),
    /// The smaller route of a version could not be fetched; the whole APK is downloading instead.
    SmallerFailed(String, String),
    /// A download found its release held back as it started (hold.rs `gate`).
    Withdrawn(String),
    /// A desktop's download could not fetch the release's changed files; its program updates anyway
    /// (desktop.rs `Synced::Skipped`).
    FilesSkipped(String, String),
    /// A desktop's update left out the files its install never had, more than the limit together
    /// (desktop.rs `LeftOut`): offered on the line and in Settings.
    LeftOut(desktop::LeftOut),
    /// The download of the files left out: how far, and how it ended ([`Updater::download_left_out`]).
    LeftOutProgress(f32),
    LeftOutDone(Result<(), String>),
}

/// Where the download of the files an update left out stands ([`Updater::download_left_out`]).
#[cfg(feature = "native")]
#[derive(Debug, Clone, PartialEq)]
pub enum LeftOutStep {
    Idle,
    Downloading(f32),
    Done,
    Failed(String),
}

/// Wakes the frame when a background thread has news (2026-11-27): a phone draws only on change
/// (engine/redraw.rs), so the update line would otherwise wait for the next touch. The context is
/// handed over by the update line's first draw ([`Updater::set_waker`]); a thread started before
/// that (the check at start) wakes it once it is there.
#[cfg(feature = "native")]
#[derive(Clone, Default)]
struct Waker(std::sync::Arc<std::sync::Mutex<Option<egui::Context>>>);

#[cfg(feature = "native")]
impl Waker {
    fn wake(&self) {
        if let Some(ctx) = self.0.lock().ok().and_then(|c| c.clone()) {
            ctx.request_repaint();
        }
    }
}

/// A background thread's way back: each message sent also wakes the frame.
#[cfg(feature = "native")]
struct Reply {
    tx: std::sync::mpsc::Sender<UpdateMsg>,
    waker: Waker,
}

#[cfg(feature = "native")]
impl Reply {
    fn send(&self, msg: UpdateMsg) {
        let _ = self.tx.send(msg);
        self.waker.wake();
    }
}

/// Where the release list comes from: GitHub's release feed ([`fetch_releases`]); a test hands in
/// its own list so no test reaches the network.
#[cfg(feature = "native")]
type Feed = fn() -> Result<Vec<ReleaseInfo>, String>;

/// How the holds the release list shows are read ([`hold::fetch`]); a test hands in its own.
#[cfg(feature = "native")]
type HoldReader = fn(Vec<(String, String, String)>) -> Vec<(String, hold::Read)>;

/// How one release's hold is read afresh, for the gate before every download, hand-off and swap
/// ([`hold::read_release`]); a test hands in its own.
#[cfg(feature = "native")]
type HoldGate = fn(&str) -> hold::Read;

/// The gate a TEST build starts with: no hold, read without the network (BUG-522, 2026-12-14). The
/// real reader asks github.com for the release's hold on the hand-over's own thread, and the inline
/// tests never replaced it, so every hand-over in a test made a real request: a 404 answered "no
/// hold" and the test passed, a slow or refused one read Unreachable and nothing was staged, and six
/// tests failed together under a busy run. Tests never leave the computer; one that checks holds sets
/// its own gate, as hold_tests.rs does.
#[cfg(all(test, feature = "native"))]
fn no_hold_in_tests(_tag: &str) -> hold::Read {
    hold::Read::NoHold
}

/// The version this run put in place of the program, if any, shared with the download's thread, which
/// sets it in the turn it swaps in ([`fetch::turn`]), so the next one knows it whatever the frame has seen.
#[cfg(feature = "native")]
#[derive(Debug, Clone, Default)]
struct InPlace(std::sync::Arc<std::sync::Mutex<Option<String>>>);

#[cfg(feature = "native")]
impl InPlace {
    fn get(&self) -> Option<String> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn set(&self, version: Option<String>) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = version;
    }
}

/// The gate on a download's or a hand-off's own thread: `version`'s hold read afresh (hold.rs
/// `gate`); a statement found is sent back first, to be remembered and obeyed.
#[cfg(feature = "native")]
fn gate_on_thread(gate: HoldGate, version: &str, reply: &Reply) -> hold::Gate {
    let read = gate(version);
    if matches!(read, hold::Read::Checked(_)) {
        reply.send(UpdateMsg::Holds(vec![(version.trim_start_matches('v').to_string(), read.clone())]));
    }
    hold::gate(&read)
}

/// How many times a desktop's download by itself tries again for a release's files when they could not
/// be fetched (desktop.rs `Synced::Skipped` `again`), counted across starts (desktop.rs `files_tries`),
/// before it installs the program without them (2026-11-29, the critic's fourth look: one failed request
/// installed the program without its files; the fifth: counted in memory, every start waited minutes
/// again). The next update catches them up either way (data_sync.rs `Held`).
#[cfg(feature = "native")]
const FILES_TRIES: u32 = 3;

/// The longest a download by itself waits before trying again after it kept failing: the wait doubles
/// from a minute with each failure in a row (the critic, 2026-11-29: a network that could never reach
/// a host asked it every minute, for ever).
#[cfg(feature = "native")]
const RETRY_MAX: std::time::Duration = std::time::Duration::from_secs(3600);

/// How long an install by itself waits after the person left the app, while the screen is on, before
/// it starts (the batch critic, 2026-11-28): someone who pressed Home to copy a code and came straight
/// back must not find the app closed by Android replacing it. With the screen off it need not wait.
#[cfg(feature = "native")]
pub const AWAY_BEFORE_INSTALL: std::time::Duration = std::time::Duration::from_secs(60);

/// How often the holds on releases are read while a version is offered, downloading or waiting: every
/// hour, whatever "How often" says (2026-11-29). The check's interval decides how soon an update is
/// found; never how soon a hold is obeyed.
#[cfg(feature = "native")]
const HOLD_READ_EVERY: std::time::Duration = std::time::Duration::from_secs(3600);

/// The time between looks the choice `id` of data/updater/check_every.json names; `None` for a
/// choice of 0 seconds, which looks only when the app starts.
#[cfg(feature = "native")]
fn interval_of(id: &str) -> Option<std::time::Duration> {
    let seconds = choices::every(id).seconds;
    (seconds > 0).then(|| std::time::Duration::from_secs(seconds))
}

/// How often, while an update waits for an unmetered network, the app asks again whether it is on
/// one (a cheap question to Android, not a download).
#[cfg(feature = "native")]
const NETWORK_RECHECK: std::time::Duration = std::time::Duration::from_secs(60);

/// How often, in downloaded bytes, a download by itself asks again whether the phone is still off
/// mobile data (2026-11-28): every 8 MiB, about twenty times in an APK.
#[cfg(feature = "native")]
const NETWORK_RECHECK_BYTES: u64 = 8 * 1024 * 1024;

/// The app away from the screen ([`Updater::left_app`]): when the person left, and whether they left
/// words behind (a text box with the keyboard, or text typed and not yet sent or saved).
#[cfg(feature = "native")]
#[derive(Debug, Clone, Copy)]
struct Away {
    since: std::time::Instant,
    busy: bool,
}

/// The updater. Stores preferences and manages update lifecycle.
#[cfg(feature = "native")]
pub struct Updater {
    pub channel: UpdateChannel,
    pub state: UpdateState,
    pub current_version: String,
    pub available_releases: Vec<ReleaseInfo>,
    /// How often the app looks while it runs (Settings > Updates "How often", 2026-11-29): the id of
    /// a choice in data/updater/check_every.json, kept as config.json `update_check_every`
    /// ([`Self::set_check_every`]).
    pub check_every: String,
    /// The time between looks the choice names; `None`: only when the app starts.
    check_interval: Option<std::time::Duration>,
    /// How often the holds are read while a version is offered, downloading or waiting: every hour,
    /// whatever "How often" says ([`HOLD_READ_EVERY`]); a test makes it nothing.
    hold_read_every: std::time::Duration,
    /// When the last check started (or the updater was made). A clock, not a sum of frame times
    /// (2026-11-27): the frame's time step is capped for the simulation, and a phone draws only on
    /// change, so summing frames reached an hour far later than an hour.
    last_check: std::time::Instant,
    /// What this build installs: a desktop binary or the phone's APK.
    pub target: UpdateTarget,
    /// Where the release list comes from ([`Feed`]).
    feed: Feed,
    /// Wakes the frame when a background thread has news ([`Waker`]).
    waker: Waker,
    /// The step of the line the person said Not now to, for this run ([`Self::line_step`]): an offer,
    /// a version downloaded and waiting, or a stopped download, of one version. Settings > Updates
    /// still shows it; a newer version, a download started, or any other step shows again.
    offer_hidden: Option<String>,
    /// The version the person said Not now to: it neither downloads nor installs by itself for the
    /// rest of this run (2026-11-28, the batch critic: Not now had only hidden the line).
    held: Option<String>,
    /// Every background thread's way back, kept for the updater's life (2026-11-28): the phone's
    /// release check and its hand-off to Android run beside a check, so no thread's reply is dropped
    /// by another starting. The release check's and the hand-off's replies name their version, and a
    /// download's stop is taken only while a download is under way, so an old reply is not news.
    tx: std::sync::mpsc::Sender<UpdateMsg>,
    rx: std::sync::mpsc::Receiver<UpdateMsg>,
    /// The phone's choice: ask, or install by itself ([`InstallMode`]). Kept with the settings
    /// (config.rs `update_install`).
    pub install_mode: InstallMode,
    /// "Also download on mobile data" (Settings, Updates, the phone; off by default; config.rs
    /// `update_mobile_data`): an install by itself downloads on its own on a metered network too.
    /// The operator, 2026-11-28: "Default to install by itself, with the option to auto download on
    /// wifi, and for people with unlimited data they can have it auto-update on mobile data."
    pub on_mobile_data: bool,
    /// "Only while charging" (Settings, Updates; off by default; config.rs `update_charging_only`,
    /// 2026-11-29): a download or an install the updater starts by itself waits until the device is
    /// charging; a person's own Download or Install never asks (power.rs).
    pub charging_only: bool,
    /// Whether the device is charging: the phone asks Android (phone.rs `charging`), a desktop its
    /// operating system (power.rs `desktop_allows`); a test hands in its own.
    power: fn() -> bool,
    /// When to ask again whether the device is charging, while an install by itself waits for the
    /// charger (asked at most once a minute, not on every tick).
    next_power_check: Option<std::time::Instant>,
    /// This is a developer's build (desktop.rs `dev_build`, asked at start): it never updates by
    /// itself. True until asked, so nothing updates by itself before the start has looked.
    dev_build: bool,
    /// Stay connected is on (rung A4): the engine says so as the person leaves the app, so an install
    /// by itself first posts a notice that staying connected stops until the app is opened again.
    pub stay_connected: bool,
    /// This phone has seen a release whose signed manifest lists the APK (config.json
    /// `update_signed_seen`, 2026-11-28, the orchestrator's call on the batch critic's third look):
    /// after that, a release without one is suspect, not installed by itself, and the line warns
    /// before any asked install.
    pub signed_seen: bool,
    /// [`Self::signed_seen`] changed and is not saved yet: the frame takes it ([`Self::take_unsaved`])
    /// and saves the settings.
    unsaved: bool,
    /// The version whose install by itself fell back to asking (the release check did not pass,
    /// Android wanted the person, or cannot install without them): Install asks Android, and the line
    /// says why. Only for that version; a newer one tries by itself again.
    ask_this_time: Option<String>,
    /// What the line says about the version offered or waiting, instead of its usual sentence:
    /// (version, the sentence's key, the technical detail shown small under it).
    note: Option<(String, &'static str, String)>,
    /// The release check of the version offered or waiting ([`ReleaseCheck`]).
    release_check: ReleaseCheck,
    /// The smaller update's plan of the version offered or waiting ([`PlanState`]).
    plan: PlanState,
    /// The version whose smaller update was refused (a file or the data manifest not the signed one,
    /// data_sync.rs): it downloads the whole APK instead, which is checked on its own.
    smaller_refused: Option<String>,
    /// Why planning a version's smaller update chose the whole APK, for the line's small print
    /// ([`Updater::whole_reason`]): (version, the sentence's key).
    whole_why: Option<(String, &'static str)>,
    /// The size of the download under way, in bytes, for its line.
    download_size: u64,
    /// The signed statements holding releases back that this app has read (hold.rs), remembered
    /// across restarts (config.json `update_holds`): a later list without the file un-holds nothing.
    pub holds: Vec<humanity_protocol::release_hold::ReleaseHold>,
    /// Versions whose hold the release list shows and that is being read, or could not be read yet:
    /// neither offered, downloaded nor installed until it answers.
    pub(crate) holds_pending: Vec<String>,
    /// How the listed holds are read ([`HoldReader`]).
    hold_reader: HoldReader,
    /// How one release's hold is read afresh before a download, a hand-off or a swap ([`HoldGate`]).
    hold_gate: HoldGate,
    /// When the holds of every listed release were last read: once an hour in every step (the critic,
    /// 2026-11-29: the release list was read only while nothing was offered or waiting).
    last_hold_read: std::time::Instant,
    /// When a hand-off whose hold could not be read may be tried again.
    hold_retry_at: Option<std::time::Instant>,
    /// Hand-offs in a row whose hold could not be read (the wait before the next doubles).
    hold_failures: u32,
    /// Downloads by itself that failed in a row (the wait before the next doubles, [`RETRY_MAX`]).
    retry_failures: u32,
    /// The version whose smaller route could not be fetched and is downloading whole instead, and why.
    pub smaller_fell_back: Option<(String, String)>,
    /// The person closed the line saying a version was held back (for this run).
    held_closed: bool,
    /// The version whose download was under way when it was held back: thrown away when it ends.
    discard_when_done: Option<String>,
    /// The form in Settings > Updates that holds a release back (hold.rs `Form`), on the computer
    /// that holds the release key.
    pub hold_form: hold::Form,
    /// When to ask Android again whether the network is metered, while an update waits for Wi-Fi.
    next_network_check: Option<std::time::Instant>,
    /// When to fetch a release's signed manifest again after it could not be read ([`phone::Vetted::Unreachable`]).
    next_release_check: Option<std::time::Instant>,
    /// The version the person tapped Install for while its release check was not done yet: handed
    /// over as soon as the check answers (2026-11-28: no install, asked or not, before the release's
    /// signed manifest has been read).
    install_when_checked: Option<String>,
    /// A hand-off to Android is on its thread ([`Self::hand_over`]).
    handing: bool,
    /// The download under way started by itself, nobody having asked for it: a connection that stays
    /// down sends it back to waiting, to continue in a minute, instead of stopping with Try again.
    downloading_by_itself: bool,
    /// Android has a session of ours and may still answer about it ([`phone::take_answer`]).
    awaiting_android: bool,
    /// The app is away from the screen (a phone's app left: [`Self::left_app`]). `None` while it is
    /// on the screen.
    away: Option<Away>,
    /// The version the person went back from to this one (way_back.rs): not installed by itself again
    /// ([`Self::evaluate_update`]), and Settings > Updates says so, with where the copy of their things is.
    pub went_back: Option<Record>,
    /// When this run has gone on long enough to say that this version works (way_back.rs `works`), once.
    works_at: Option<std::time::Instant>,
    /// The version this start was updated to by the last hand-off to Android
    /// ([`phone::take_updated`]): the line says "Updated to" once, until Close or the next start.
    pub updated_to: Option<String>,
    /// The version this start found held back while it ran it (a desktop: desktop.rs `roll_back`): the
    /// version before it is back in its place, and the line offers Restart to go back to it now.
    pub rolled_back: Option<String>,
    /// How many of the person's edited files the last move of an update's files kept, and where
    /// (data_sync.rs `take_kept`): the line says so once.
    pub files_kept: Option<(usize, String)>,
    /// The version whose changed files could not be fetched (desktop.rs `Synced::Skipped`): its program
    /// updated anyway, and the line says its files stayed as they were.
    files_skipped: Option<(String, String)>,
    /// The version this run put in place (a desktop's), waiting for the next start: every check finds it
    /// again ([`Self::evaluate_update`]). The exe kept beside it is the one now running, so a hold on the
    /// running version rolls nothing back (the version in place is newer).
    in_place: InPlace,
    /// A desktop whose data folder is not the game's own copy to change (reached through a link: moved
    /// to another drive), though not a developer's build (2026-11-29, the critic's fourth look: Settings
    /// called it one): its program updates, its files are left as they are, and Settings says so.
    pub files_left_alone: bool,
    /// The person's answer about the files an update leaves out because the install never had them and
    /// they come to more than data/updater/large_download.json's limit (config.json `update_world_files`,
    /// the operator, 2026-11-29): "ask" (not yet), "yes" (every update fetches them, like any other
    /// file), or "not_now:<version>" (said for that release's set: Settings still offers it, and the line
    /// asks again only for a newer release).
    pub world_files: String,
    /// What the last update left out (desktop.rs `LeftOut`), offered on the line and in Settings.
    pub left_out: Option<desktop::LeftOut>,
    /// The download of the files left out, when the person chose it.
    pub left_out_step: LeftOutStep,
    /// Close on the line after that download ended (or its offer, until a newer one).
    left_out_closed: bool,
    /// This start rolled back a held version (desktop.rs `roll_back`): the boot restarts into the
    /// version before it at once ([`Self::leave_held_at_start`]), so a held version never runs on.
    restart_at_start: bool,
    /// The notes of the version this start was updated to (whats_new.rs), for What's new on the
    /// "Updated to" line, until Close.
    pub whats_new: Option<whats_new::WhatsNew>,
    /// The What's new window is open.
    pub whats_new_open: bool,
    /// This start could not move every file of an update in and put them all back (data_sync.rs
    /// `move_in`): the line says so once, until Close (the reason is logged).
    pub files_unfinished: Option<String>,
    /// What the updater asks of Android ([`phone::Android`]); a test hands in its own.
    android: phone::Android,
    /// Where the program is that runs, found at the start: its exe, and the folder of its big parts when it is in two
    /// (crates/humanity-first).
    pub place: Place,
    /// This instance was launched behind the window in front (a script's launch, not a person's:
    /// engine/launch_focus.rs `launch_in_background`), so the restart script brings the new exe
    /// back behind too (`create_restart_script`). The engine fills it in at startup (lib.rs): the
    /// launch policy is the engine's, and this updater is the GUI crate's since the crate split's
    /// rung 0, part B (2026-10-31), so it is handed the answer instead of asking. False until then,
    /// a person's launch.
    pub relaunch_behind: bool,
    /// This instance's launcher ASKED for a quiet boot (a developer's script: engine/launch_focus.rs
    /// `quiet_asked`), so a restart after an update comes back quiet and hidden too; a background
    /// launch nobody asked to be quiet comes back visible (BUG-302). Filled in by the engine beside
    /// `relaunch_behind`, for the same reason: this crate does not reach the engine.
    pub relaunch_quiet: bool,
}

#[cfg(feature = "native")]
impl Updater {
    pub fn new(current_version: &str) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let place = Place::here();
        Self {
            channel: UpdateChannel::AlwaysLatest,
            state: UpdateState::Idle,
            current_version: current_version.to_string(),
            available_releases: Vec::new(),
            check_every: choices::check_every().default.clone(),
            check_interval: interval_of(&choices::check_every().default),
            hold_read_every: HOLD_READ_EVERY,
            last_check: std::time::Instant::now(),
            target: UpdateTarget::this_build(),
            feed: fetch_releases,
            waker: Waker::default(),
            offer_hidden: None,
            held: None,
            went_back: way_back::went_back_from(&place, current_version),
            works_at: Some(std::time::Instant::now() + way_back::RAN_A_WHILE),
            tx,
            rx,
            install_mode: InstallMode::default(),
            on_mobile_data: false,
            charging_only: false,
            power: if UpdateTarget::this_build() == UpdateTarget::Phone { phone::charging } else { power::desktop_allows },
            next_power_check: None,
            dev_build: true,
            stay_connected: false,
            signed_seen: false,
            unsaved: false,
            ask_this_time: None,
            note: None,
            release_check: ReleaseCheck::None,
            plan: PlanState::None,
            smaller_refused: None,
            whole_why: None,
            download_size: 0,
            holds: Vec::new(),
            holds_pending: Vec::new(),
            hold_reader: hold::fetch,
            #[cfg(not(test))]
            hold_gate: hold::read_release,
            #[cfg(test)]
            hold_gate: no_hold_in_tests,
            last_hold_read: std::time::Instant::now(),
            hold_retry_at: None,
            hold_failures: 0,
            retry_failures: 0,
            smaller_fell_back: None,
            held_closed: false,
            discard_when_done: None,
            hold_form: hold::Form::default(),
            next_network_check: None,
            next_release_check: None,
            install_when_checked: None,
            handing: false,
            downloading_by_itself: false,
            awaiting_android: false,
            away: None,
            updated_to: None,
            whats_new: None,
            whats_new_open: false,
            rolled_back: None,
            files_kept: None,
            files_skipped: None,
            in_place: InPlace::default(),
            files_left_alone: false,
            world_files: "ask".into(),
            left_out: None,
            left_out_step: LeftOutStep::Idle,
            left_out_closed: false,
            restart_at_start: false,
            files_unfinished: None,
            android: phone::ANDROID,
            place,
            relaunch_behind: false,
            relaunch_quiet: false,
        }
    }

    /// A background thread's way back to this updater ([`Reply`]).
    fn reply(&self) -> Reply {
        Reply { tx: self.tx.clone(), waker: self.waker.clone() }
    }

    /// Check for updates (spawns background thread). Also Settings' Check now, which looks once
    /// even while looking is turned off. Not while a check or a download is under way (2026-11-28,
    /// the batch critic: a check during a download could start a second download into the same file).
    pub fn check_now(&mut self) {
        if matches!(self.state, UpdateState::Checking | UpdateState::Downloading { .. }) {
            return;
        }
        self.state = UpdateState::Checking;
        self.last_check = std::time::Instant::now();

        let reply = self.reply();
        let feed = self.feed;

        std::thread::spawn(move || match feed() {
            Ok(releases) => reply.send(UpdateMsg::Releases(releases)),
            Err(e) => reply.send(UpdateMsg::Error(e)),
        });
    }

    /// Choose how often the app looks while it runs (Settings > Updates "How often"; config.rs on
    /// start): the choice `id` names in data/updater/check_every.json. For an id it does not list the
    /// app looks as often as the default says, and the id is kept, as the graphics levels are
    /// (config.rs `kept_level`).
    pub fn set_check_every(&mut self, id: &str) {
        self.check_every = if id.is_empty() { choices::check_every().default.clone() } else { id.to_string() };
        self.check_interval = interval_of(id);
    }

    /// The check at start (engine_boot.rs): only while "Look for updates" is on. Turned off, the
    /// app never asks GitHub whether there is a new version, at start or later ([`Self::poll`]).
    pub fn check_at_start(&mut self) {
        // A developer's build never updates by itself (desktop.rs `dev_build`): asked once, here, at
        // start, once the data folder is known.
        self.dev_build = self.target == UpdateTarget::Desktop && desktop::dev_build();
        self.files_left_alone = self.target == UpdateTarget::Desktop && !self.dev_build && desktop_updates_folder().is_none();
        if self.channel == UpdateChannel::AlwaysLatest {
            self.check_now();
        }
    }

    /// Hand over the context whose frame a background thread wakes ([`Waker`]). Cheap; the update
    /// line calls it as it draws.
    pub fn set_waker(&self, ctx: &egui::Context) {
        if let Ok(mut held) = self.waker.0.lock() {
            if held.is_none() {
                *held = Some(ctx.clone());
            }
        }
    }

    /// Start downloading a specific version. Not while a download is under way: one at a time.
    pub fn download_version(&mut self, version: &str) {
        if matches!(self.state, UpdateState::Downloading { .. }) {
            return;
        }
        // A release held back is never downloaded, by the line, Try again or the version picker.
        if !self.may_install(version) {
            return;
        }
        if self.target == UpdateTarget::Phone {
            self.download_for_phone(version);
            return;
        }
        // A download the person asked for.
        self.download_desktop(version, false);
    }

    /// The desktop's download (download_and_apply): the release's program, checked against its signed
    /// record, with its changed files (desktop.rs), then swapped in. `by_itself`: Install by itself
    /// started it (settle_desktop), so "Only while charging" may stop it and a stop is tried again later.
    fn download_desktop(&mut self, version: &str, by_itself: bool) {
        self.downloading_by_itself = by_itself;
        let job = match self.desktop_download(version, by_itself) {
            Ok(job) => job,
            Err(why) => {
                self.state = UpdateState::Error(why);
                return;
            }
        };
        self.download_size = job.size;
        self.state = UpdateState::Downloading { version: version.to_string(), progress: 0.0 };
        let reply = self.reply();
        std::thread::spawn(move || {
            let ver = job.version.clone();
            match download_and_apply(&job, &reply) {
                Ok(()) => reply.send(UpdateMsg::Applied(ver)),
                Err(f) if f.detail == HELD_BACK => reply.send(UpdateMsg::Withdrawn(ver)),
                Err(f) => reply.send(UpdateMsg::Failed(f.key, f.detail)),
            }
        });
    }

    /// What [`Self::download_desktop`]'s thread needs, or why `version` cannot be downloaded.
    fn desktop_download(&self, version: &str, by_itself: bool) -> Result<DesktopDownload, String> {
        let release = self.available_releases.iter().find(|r| r.tag_name == version).cloned();
        let (url, size, manifest_url, sig_url) = match &release {
            Some(release) => {
                let Some(asset) = find_platform_asset(&release.assets) else {
                    return Err(humanity_core::i18n::t("app_update.why.no_binary").to_string());
                };
                // The signed manifest and its signature ride as release assets.
                (asset.browser_download_url.clone(), asset.size, find_asset_url(&release.assets, MANIFEST_NAME), find_asset_url(&release.assets, MANIFEST_SIG_NAME))
            }
            // Only the binary's address, from the offer (no release list): no manifest, so with the
            // release keys in this build it is refused before anything downloads.
            None => match &self.state {
                UpdateState::Available { version: av, download_url, asset_size, .. } if av == version => (download_url.clone(), *asset_size, None, None),
                _ => return Err(humanity_core::i18n::tf("app_update.why.version_not_found", &[("version", &version)])),
            },
        };
        let asset_name = url.rsplit('/').next().unwrap_or_default().to_string();
        Ok(DesktopDownload {
            version: version.to_string(),
            urls: download_urls(version, &asset_name, &url),
            asset_name,
            size,
            manifest_url,
            sig_url,
            keys: humanity_protocol::release_signature::embedded_pubkeys(),
            place: self.place.clone(),
            in_place: self.in_place.clone(),
            charging: (by_itself && self.charging_only).then_some(self.power),
            files_must_come: by_itself && desktop_updates_folder().is_some_and(|dir| desktop::files_tries(&dir, version) < FILES_TRIES),
            gate: self.hold_gate,
            trial: self.trial_for(version),
            current: self.current_version.clone(),
            notes: self.notes_job(version),
            files: if release.is_some() { self.desktop_job(version) } else { None },
        })
    }

    /// How `version` is tried before it goes in ([`DesktopDownload::trial`]).
    fn trial_for(&self, version: &str) -> Option<Trial> {
        #[cfg(not(target_os = "android"))]
        return is_newer(version.trim_start_matches('v'), &self.current_version).then_some(trial::trial as Trial);
        #[cfg(target_os = "android")]
        return None;
    }

    /// The phone's download ([`phone::download_apk`]): the release's APK, checked against the
    /// checksum beside it, into the app's updates folder. Ready means downloaded and checked. A
    /// download the person asked for runs to the end on any network.
    fn download_for_phone(&mut self, version: &str) {
        self.download_for_phone_watched(version, false, false);
    }

    /// [`Self::download_for_phone`], and with `watch_network` (a download by itself, mobile data not
    /// allowed) it asks Android every few megabytes whether the phone is still on an unmetered network
    /// and stops cleanly when it moved onto mobile data (2026-11-28, the batch critic's second review):
    /// the offer then waits for Wi-Fi again. `by_itself`: nobody asked for it, so a connection that
    /// stays down waits and tries again in a minute instead of stopping with Try again. Either way the
    /// next download continues where this one stopped (2026-11-28, fetch.rs: the part is kept).
    fn download_for_phone_watched(&mut self, version: &str, watch_network: bool, by_itself: bool) {
        self.downloading_by_itself = by_itself;
        let fail = |r: phone::Refusal| UpdateState::Failed { version: version.to_string(), key: r.words_key(), detail: r.detail() };
        let Some(release) = self.available_releases.iter().find(|r| r.tag_name == version) else {
            self.state = fail(phone::Refusal::Download(humanity_core::i18n::tf("app_update.why.not_in_list", &[("version", &version)])));
            return;
        };
        let Some((apk, sum)) = phone::apk_assets(&release.assets) else {
            self.state = fail(phone::Refusal::NoChecksum(humanity_core::i18n::tf("app_update.why.no_apk", &[("version", &version), ("apk", &phone::APK_NAME), ("sum", &phone::APK_SUM_NAME)])));
            return;
        };
        let Some(folder) = phone::folder() else {
            self.state = fail(phone::Refusal::NotAPhone);
            return;
        };
        let (apk_urls, sum_url, whole_size) = (download_urls(version, phone::APK_NAME, &apk.browser_download_url), sum.browser_download_url.clone(), apk.size);
        // The smaller update when the release offers one (2026-11-28, data_sync.rs): planned on the
        // download's own thread, so only when a download is really going to happen (the critic,
        // 2026-11-29: planning on every pass fetched the data manifest and hashed every file on
        // mobile data that was not going to download). A plan made earlier this run is used as it is.
        let planned = self.plan_of(version).cloned();
        let job = if planned.is_none() { self.plan_job(version) } else { None };
        if job.is_some() {
            self.plan = PlanState::Running(version.to_string());
        }
        self.download_size = planned.as_ref().map_or(whole_size, data_sync::Plan::bytes);
        // A note about the offer (waiting for Wi-Fi, say) is not about the download.
        self.note = None;
        self.state = UpdateState::Downloading { version: version.to_string(), progress: 0.0 };
        let d = PhoneDownload {
            ver: version.to_string(),
            apk_urls,
            sum_url,
            whole_size,
            folder,
            planned,
            job,
            sources: vec![data_sync::SOURCE.to_string()],
            plan_fn: self.android.plan,
            inspect_fn: self.android.inspect,
            gate_fn: self.hold_gate,
            metered: self.android.metered,
            watch_network,
            charging: (by_itself && self.charging_only).then_some(self.power),
            notes: self.notes_job(version),
            notes_sha: match &self.release_check {
                ReleaseCheck::Done(v, phone::Vetted::Signed(signed)) if v == version => signed.notes.clone(),
                _ => None,
            },
        };
        let reply = self.reply();
        std::thread::spawn(move || phone_download(d, &reply));
    }

    /// The phone's Install: hand the checked download to Android's installer ([`Self::hand_over`]),
    /// without a question when "Install by itself" is chosen and this version may
    /// ([`Self::installs_without_asking`]), otherwise asking. Never before the release's signed
    /// manifest has been read (2026-11-28, the batch critic's second review): when it lists the APK,
    /// Android is handed only those bytes in either mode; when the check is not done yet, or found
    /// anything but a signed listing (read again then, the third look), Install waits for it and goes
    /// on by itself once it answers. The state stays Ready, so a person who
    /// closed Android's question can tap Install again; a failure says why on the line.
    pub fn install_downloaded(&mut self) {
        // A release of files only has nothing to install: its files move in at the next start.
        if self.waiting_files_only() {
            return;
        }
        let UpdateState::Ready { version } = &self.state else { return };
        let version = version.clone();
        // Held back, or its hold not read yet: never handed to Android (hold.rs).
        if !self.may_install(&version) {
            return;
        }
        match &self.release_check {
            ReleaseCheck::Done(v, phone::Vetted::Signed(_)) if *v == version => {
                let by_itself = self.installs_without_asking(&version);
                self.hand_over(&version, by_itself);
            }
            // Refused: the release check turns it into a refusal itself (settle_by_itself).
            ReleaseCheck::Done(v, phone::Vetted::Refused(_)) if *v == version => {}
            ReleaseCheck::Running(v) if *v == version => {
                self.install_when_checked = Some(version.clone());
                self.say(&version, "app_update.checking_release", String::new(), false);
            }
            // Any verdict but "signed" is read again first, a few kilobytes (the batch critic's
            // third look, 2026-11-28): a release's manifest is signed and uploaded after its build,
            // so an early "no manifest" may be stale by the time the person taps Install; and a tap
            // tries an unreachable manifest at once, not at the next minute.
            _ => {
                self.install_when_checked = Some(version.clone());
                self.next_release_check = None;
                self.say(&version, "app_update.checking_release", String::new(), false);
                self.start_release_check(&version);
            }
        }
    }

    /// Whether "Only while charging" lets a step the updater takes by itself run now: the setting is
    /// off, or the device is charging (power.rs). A person's own Download or Install never asks this.
    fn charging_allows(&self) -> bool {
        !self.charging_only || (self.power)()
    }

    /// The phone app downloads a version on its own when it finds one, and installs it without asking
    /// where it may: "Install by itself" (Settings, Updates; the default) is chosen.
    pub fn by_itself(&self) -> bool {
        self.target == UpdateTarget::Phone && self.install_mode == InstallMode::ByItself
    }

    /// The APK's SHA-256 as the release's signed manifest names it, once the release check of
    /// `version` found such a manifest listing it ([`phone::Vetted::Signed`]).
    fn signed_hash(&self, version: &str) -> Option<&str> {
        match &self.release_check {
            // The update APK (the program alone, data_sync.rs) when that is what waits: its own hash
            // in the same signed manifest, the only bytes Android is handed then.
            ReleaseCheck::Done(v, phone::Vetted::Signed(signed)) if v == version => match (self.android.waiting)(version) {
                Some(phone::Waiting::Update) => signed.update_apk.as_ref().map(|(sha, _)| sha.as_str()),
                _ => Some(signed.apk.as_str()),
            },
            _ => None,
        }
    }

    /// Whether `version` is handed to Android without a question: "Install by itself" is chosen,
    /// this version has not fallen back to asking, and it passed the release check.
    pub fn installs_without_asking(&self, version: &str) -> bool {
        self.by_itself() && self.ask_this_time.as_deref() != Some(version) && self.signed_hash(version).is_some()
    }

    /// The release this app runs: its own version, or on a phone the release of files only moved in
    /// for it since (data_sync.rs `data_version`), so that release is not offered again.
    fn installed_version(&self) -> String {
        if self.target == UpdateTarget::Phone {
            if let Some(v) = phone::folder().and_then(|dir| data_sync::data_version(&dir, &self.current_version)) {
                return v;
            }
        }
        self.current_version.clone()
    }

    /// The version offered or downloaded and waiting, if the updater is at one of those steps.
    fn offered_or_waiting(&self) -> Option<&str> {
        match &self.state {
            UpdateState::Available { version, .. } | UpdateState::Ready { version } => Some(version.as_str()),
            _ => None,
        }
    }

    /// What the line says about the version offered or waiting, when not its usual sentence: the
    /// sentence's key and the technical detail ([`Self::note`]).
    pub fn note_shown(&self) -> Option<(&'static str, &str)> {
        let version = self.offered_or_waiting()?;
        self.note.as_ref().filter(|(v, _, _)| v == version).map(|(_, key, detail)| (*key, detail.as_str()))
    }

    /// The size of the download under way, in bytes (0 when unknown).
    pub fn download_size(&self) -> u64 {
        self.download_size
    }

    /// The APK's size in the newest phone release the updater knows of, for Settings' words about
    /// mobile data (read from the release, never written down).
    /// And whether it is the update APK's (the program alone, 2026-11-28, data_sync.rs: what an update
    /// usually downloads now) rather than the whole APK's.
    pub fn newest_apk_size(&self) -> Option<(u64, bool)> {
        self.available_releases.iter().filter(|r| !r.draft && !r.prerelease).find_map(|r| {
            let (apk, _) = phone::apk_assets(&r.assets)?;
            Some(match r.assets.iter().find(|a| a.name == data_sync::UPDATE_APK_NAME) {
                Some(update) => (update.size, true),
                None => (apk.size, false),
            })
        })
    }

    /// Say `key` (and `detail`, small) on the line about `version`, and, when `ask`, have this version
    /// install by asking after all.
    fn say(&mut self, version: &str, key: &'static str, detail: String, ask: bool) {
        if ask {
            self.ask_this_time = Some(version.to_string());
        }
        self.note = Some((version.to_string(), key, detail));
    }

    /// Stream the checked download of `version` into Android's session on a thread ([`phone::stage`];
    /// by itself with the signed hash, so Android gets only those bytes). It is handed over when the
    /// thread answers ([`Self::handed`]). One at a time.
    fn hand_over(&mut self, version: &str, by_itself: bool) {
        if self.handing {
            return;
        }
        // The signed hash whenever the release's signed manifest lists the APK, in BOTH modes (the
        // batch critic's second review, 2026-11-28): asking, Android's one generic confirmation is no
        // protection against a file swapped after the manifest was made. Empty only for a release
        // with no signed manifest listing the APK, which only ever installs by asking.
        let sha256 = self.signed_hash(version).unwrap_or_default().to_string();
        // An update APK (the program alone) waiting with no signed hash came by the certificate route
        // (2026-12-04, BUG-460; data_sync.rs `Vouch::UpdateApk`): it matched its checksum and its
        // certificate was found to be the installed app's before a single file was staged, and only then
        // was its ready mark written. Like a whole APK with no signed manifest, it is handed over only by
        // asking (by_itself needs the signed hash, `installs_without_asking`), and Android refuses it
        // unless its certificate is the installed app's. Until that day one was refused here (2026-11-29,
        // the critic: it went out unchecked, when only the signed route could have downloaded it).
        if sha256.is_empty() && (self.android.waiting)(version) == Some(phone::Waiting::Update) {
            log::info!("Updater: the update APK waiting for {version} was checked by its certificate; Android asks before installing it");
        }
        self.handing = true;
        let (reply, stage, ver, gate) = (self.reply(), self.android.stage, version.to_string(), self.hold_gate);
        log::info!("Updater: streaming {ver} into Android's installer{}", if by_itself { " to install by itself" } else { ", which asks the person" });
        std::thread::spawn(move || {
            // The release's hold, read afresh immediately before Android is handed anything
            // (hold.rs `gate`, the critic's first finding of 2026-11-29).
            let result = match gate_on_thread(gate, &ver, &reply) {
                hold::Gate::Go => stage(&ver, by_itself, &sha256),
                hold::Gate::Held(_) => Err(phone::Refusal::Held),
                hold::Gate::Wait(why) => Err(phone::Refusal::HoldUnreadable(why)),
            };
            reply.send(UpdateMsg::Handed(ver, by_itself, result));
        });
    }

    /// What became of streaming a version into Android's session ([`UpdateMsg::Handed`]). An install
    /// the person asked for is handed over at once; one by itself only if the person is still away,
    /// left no words behind, and the version is still the one waiting, else it is dropped (they came
    /// back meanwhile, and Android would end the app in front of them).
    fn handed(&mut self, version: String, by_itself: bool, result: Result<phone::Handoff, phone::Refusal>) {
        self.handing = false;
        match result {
            Ok(phone::Handoff::Staged) => {
                self.hold_failures = 0;
                let still_waiting = matches!(&self.state, UpdateState::Ready { version: v } if *v == version);
                let still_away = self.away.is_some_and(|a| !a.busy) && self.held.as_deref() != Some(version.as_str());
                // Asked again now, not trusted from before the stream (2026-11-28, the batch critic's
                // second review): the screen may have timed out, the 170 MB stream started, and the
                // person woken the phone and unlocked it before the app came back to the screen.
                let still_unwatched = self.away.is_some_and(|a| a.since.elapsed() >= AWAY_BEFORE_INSTALL) || !(self.android.screen_on)();
                if !still_waiting || (by_itself && !(still_away && still_unwatched)) {
                    log::info!("Updater: {version} was streamed, but the person came back (or it no longer waits): dropped");
                    (self.android.abandon)();
                    return;
                }
                if self.target == UpdateTarget::Phone {
                    phone::mark_handed(&version);
                }
                if by_itself && self.stay_connected {
                    (self.android.tell_updating)(&version);
                }
                match (self.android.commit)() {
                    Ok(()) => {
                        self.awaiting_android = true;
                        let key = if by_itself { "app_update.installing_by_itself" } else { "app_update.asking" };
                        self.say(&version, key, String::new(), false);
                    }
                    Err(r) => {
                        phone::unmark_handed();
                        log::warn!("Updater: Android did not take {version}: {}", r.detail());
                        self.say(&version, r.words_key(), r.detail(), false);
                    }
                }
            }
            Ok(phone::Handoff::NeedsPerson { key, detail }) => {
                log::info!("Updater: {version} cannot install by itself here ({key}): it asks the person. {detail}");
                self.say(&version, key, detail, true);
            }
            Err(phone::Refusal::Missing(name)) => {
                let r = phone::Refusal::Missing(name);
                self.state = UpdateState::Failed { version, key: r.words_key(), detail: r.detail() };
            }
            // Held back, found as it was about to be handed over: the statement came just before
            // this and was obeyed (the download deleted, the line says so).
            Err(phone::Refusal::Held) => log::warn!("Updater: {version} was held back; Android was handed nothing"),
            // Whether it was held back could not be read: nothing is handed over now; tried again in
            // a minute (an install by itself) or at the next Install.
            Err(r @ phone::Refusal::HoldUnreadable(_)) => {
                log::info!("Updater: {version} waits: {}", r.detail());
                // A minute, then two, four ... up to an hour while it stays unreadable (the critic's
                // second look: every minute, without end).
                let wait = NETWORK_RECHECK.saturating_mul(1u32 << self.hold_failures.min(6)).min(RETRY_MAX);
                self.hold_failures += 1;
                self.hold_retry_at = Some(std::time::Instant::now() + wait);
                self.say(&version, r.words_key(), r.detail(), false);
            }
            // Not the release that was signed: deleted, and nothing offered to install, in either
            // mode (the batch critic's second review, 2026-11-28).
            Err(r @ phone::Refusal::NotSigned(_)) => {
                log::warn!("Updater: {version} is not the release that was signed, so it was deleted: {}", r.detail());
                phone::discard(&version);
                self.state = UpdateState::Failed { version, key: r.words_key(), detail: r.detail() };
            }
            Err(r) => {
                log::warn!("Updater: Android's installer did not take {version}: {}", r.detail());
                self.say(&version, r.words_key(), r.detail(), false);
            }
        }
    }

    /// Android's answer about the session it was handed ([`phone::take_answer`]).
    fn answered(&mut self, answer: phone::Answer) {
        self.awaiting_android = false;
        phone::unmark_handed();
        let UpdateState::Ready { version } = &self.state else { return };
        let version = version.clone();
        log::info!("Updater: Android answered about {version}: {answer:?}");
        match answer {
            phone::Answer::Confirm => self.say(&version, "app_update.fallback_confirm", String::new(), true),
            phone::Answer::Declined => self.say(&version, "app_update.declined", String::new(), false),
            // Android found the file itself damaged: downloading it again is the way on.
            phone::Answer::Failed { key: "app_update.failed_invalid", detail } => {
                self.state = UpdateState::Failed { version, key: "app_update.failed_invalid", detail };
            }
            phone::Answer::Failed { key, detail } => self.say(&version, key, detail, false),
        }
    }

    /// The person left the app (a phone's `suspended`, engine/app_lifecycle.rs): `busy` when they left
    /// words behind, a text box with the keyboard or text typed and not yet sent or saved
    /// (src/gui/drafts.rs `unsent_words`), which Android ending the app would lose.
    pub fn left_app(&mut self, busy: bool) {
        self.away = Some(Away { since: std::time::Instant::now(), busy });
        self.regate_files_only();
        self.install_if_away();
    }

    /// The person came back to the app: it is in use again, so nothing installs by itself.
    pub fn came_back(&mut self) {
        self.away = None;
    }

    /// Install by itself, now, when everything allows it: "Install by itself" is chosen, the person
    /// is away and left no words behind, a version is downloaded and waiting that they did not say
    /// Not now to, it passed the release check and has not fallen back to asking, no hand-off is under
    /// way, and either the screen is off or they have been away [`AWAY_BEFORE_INSTALL`]. Called as
    /// they leave and on each tick while away (engine/event_loop.rs).
    pub fn install_if_away(&mut self) {
        let Some(away) = self.away else { return };
        if away.busy || self.handing || self.awaiting_android || self.waiting_files_only() || self.hold_retry_at.is_some_and(|t| std::time::Instant::now() < t) {
            return;
        }
        let UpdateState::Ready { version } = &self.state else { return };
        let version = version.clone();
        if self.held.as_deref() == Some(version.as_str()) || !self.installs_without_asking(&version) || !self.may_install(&version) {
            return;
        }
        if away.since.elapsed() < AWAY_BEFORE_INSTALL && (self.android.screen_on)() {
            return;
        }
        // "Only while charging": the install by itself waits for the charger, asked once a minute.
        if self.charging_only {
            let now = std::time::Instant::now();
            if self.next_power_check.is_some_and(|t| now < t) {
                return;
            }
            if !(self.power)() {
                self.next_power_check = Some(now + NETWORK_RECHECK);
                return;
            }
            self.next_power_check = None;
        }
        self.hand_over(&version, true);
    }

    /// Each poll, on a phone: the release check (the release's signed manifest fetched, a few
    /// kilobytes, [`phone::vet`]) of the version downloaded and waiting, in either mode, and with
    /// "Install by itself" also of the version offered. Then:
    /// - a manifest that lists the APK: an Install waiting for the check goes on, Android handed only
    ///   those bytes; with "Install by itself" an offered version downloads on its own on an unmetered
    ///   network, or on mobile data too when the person allowed it, otherwise the line offers it with
    ///   its size and Download, saying why;
    /// - no manifest, or one that does not list the APK: it can only be installed by asking, and the
    ///   line says which (the check's own words, small, under it); once this phone has seen a signed
    ///   listing ([`Self::signed_seen`]) such a release is suspect: the line warns instead, and an
    ///   Install tapped before the warning showed waits for the next;
    /// - a manifest that does not check out: refused, its file deleted, nothing offered to install;
    /// - a manifest that could not be read: tried again in a minute (an Install waiting too);
    ///   nothing installs meanwhile.
    fn settle_by_itself(&mut self) {
        if self.target != UpdateTarget::Phone {
            return;
        }
        let Some(version) = self.offered_or_waiting().map(str::to_string) else { return };
        let offered = matches!(self.state, UpdateState::Available { .. });
        let now = std::time::Instant::now();
        let vetted = match &self.release_check {
            ReleaseCheck::Running(v) if *v == version => return,
            ReleaseCheck::Done(v, vetted) if *v == version => vetted.clone(),
            _ => {
                self.start_release_check(&version);
                return;
            }
        };
        // "Ask me first", a version offered: the check only; nothing downloads by itself and the line
        // says nothing more. (The smaller update is planned when a download starts, on its thread.)
        if offered && !self.by_itself() {
            return;
        }
        let install_waiting = self.install_when_checked.as_deref() == Some(version.as_str());
        match vetted {
            phone::Vetted::Refused(why) => {
                log::warn!("Updater: {version}'s signed release manifest does not check out, so it is refused: {why}");
                self.install_when_checked = None;
                let r = phone::Refusal::RecordInvalid(why);
                if !offered {
                    phone::discard(&version);
                }
                self.state = UpdateState::Failed { version, key: r.words_key(), detail: r.detail() };
                return;
            }
            phone::Vetted::Unreachable(why) => {
                // Once a minute, an Install waiting too (the batch critic's third look, 2026-11-28:
                // a waiting Install re-fetched on every poll, a tight loop, and the line never said
                // why). A tap on Install tries at once (install_downloaded).
                if self.next_release_check.is_some_and(|t| now >= t) {
                    self.next_release_check = None;
                    self.start_release_check(&version);
                } else if self.next_release_check.is_none() {
                    self.next_release_check = Some(now + NETWORK_RECHECK);
                    if !offered {
                        self.say(&version, "app_update.check_unreachable", why, false);
                    }
                }
                return;
            }
            phone::Vetted::NoManifest | phone::Vetted::NotListed => {
                let first = self.ask_this_time.as_deref() != Some(version.as_str());
                // Suspect once this phone has seen a signed record listing the APK (the
                // orchestrator's call on the batch critic's third look, 2026-11-28): the project's
                // releases carry one, so a release without one is not normal.
                let suspect = self.signed_seen;
                if first {
                    let which = if vetted == phone::Vetted::NoManifest {
                        humanity_core::i18n::t("app_update.why.no_manifest").to_string()
                    } else {
                        humanity_core::i18n::tf("app_update.why.not_listed", &[("file", &phone::APK_NAME)])
                    };
                    log::warn!("Updater: {version}: {which}; it can only be installed by asking{}", if suspect { " (suspect: this phone has seen signed releases)" } else { "" });
                    let key = match (suspect, offered) {
                        (true, true) => "app_update.suspect_offer",
                        (true, false) => "app_update.suspect_unsigned",
                        (false, true) => "app_update.offer_unverified",
                        (false, false) => "app_update.fallback_unverified",
                    };
                    self.say(&version, key, which, true);
                }
                if install_waiting {
                    self.install_when_checked = None;
                    // A suspect release is handed to Android only after its warning was on the line:
                    // an Install tapped before the check answered shows the warning, and the next
                    // Install asks Android.
                    if !(suspect && first) {
                        self.hand_over(&version, false);
                    }
                }
                return;
            }
            phone::Vetted::Signed(_) => {}
        }
        if install_waiting {
            self.install_when_checked = None;
            let by_itself = self.installs_without_asking(&version);
            self.hand_over(&version, by_itself);
            return;
        }
        if !offered || self.held.as_deref() == Some(version.as_str()) || self.ask_this_time.as_deref() == Some(version.as_str()) {
            return;
        }
        // Not before the wait is up after a download that stopped (the network gone, the phone moved
        // onto mobile data), with mobile data allowed too: that would try again on every poll.
        if self.next_network_check.is_some_and(|t| now < t) {
            return;
        }
        // "Only while charging" (2026-11-29): the download by itself waits for the charger, asked
        // again in a minute; Download on the line still fetches it now.
        if !self.charging_allows() {
            self.next_network_check = Some(now + NETWORK_RECHECK);
            self.say(&version, "app_update.offer_charging", String::new(), false);
            return;
        }
        if self.on_mobile_data {
            log::info!("Updater: {version} found; downloading it by itself (mobile data allowed)");
            self.download_for_phone_watched(&version, false, true);
            return;
        }
        self.next_network_check = Some(now + NETWORK_RECHECK);
        if (self.android.metered)() {
            self.say(&version, "app_update.offer_metered", String::new(), false);
        } else {
            log::info!("Updater: {version} found; downloading it by itself on an unmetered network");
            self.download_for_phone_watched(&version, true, true);
        }
    }

    /// The smaller update's parts on the release `version`, when it carries them all and the smaller
    /// route was not refused this run: the data manifest, the update APK (and its size) and the update
    /// APK's checksum. Cheap (a look through the release's asset list), so the line asks it every frame.
    fn smaller_parts(&self, version: &str) -> Option<(String, &ReleaseAsset, String)> {
        if self.target != UpdateTarget::Phone || self.smaller_refused.as_deref() == Some(version) {
            return None;
        }
        let release = self.available_releases.iter().find(|r| r.tag_name == version)?;
        let data_manifest = find_asset_url(&release.assets, &data_sync::data_manifest_name(version))?;
        let update = release.assets.iter().find(|a| a.name == data_sync::UPDATE_APK_NAME)?;
        let sum = find_asset_url(&release.assets, data_sync::UPDATE_APK_SUM_NAME)?;
        Some((data_manifest, update, sum))
    }

    /// What planning the smaller update of `version` needs, when the release carries the smaller
    /// update's parts and the smaller route was not refused this run (data_sync.rs `make_plan`, run on the
    /// download's own thread). `None`: the whole APK.
    ///
    /// WHAT VOUCHES FOR ITS FILES (2026-12-04, BUG-460; data_sync.rs `Vouch` says why each is enough):
    /// the release's signed manifest when this run's release check found one listing the data manifest
    /// and the update APK; otherwise the update APK itself, through its certificate. Until that day a
    /// release with no signed manifest (most of them, for hours or days after they came out) took the
    /// whole APK, 162.6 MiB instead of 42.1 MiB and the few files that changed.
    fn plan_job(&self, version: &str) -> Option<data_sync::PlanJob> {
        let (data_manifest_url, update, sum_url) = self.smaller_parts(version)?;
        let vouch = match &self.release_check {
            ReleaseCheck::Done(v, phone::Vetted::Signed(signed)) if v == version && signed.data_manifest.is_some() && signed.update_apk.is_some() => data_sync::Vouch::Signed(signed.clone()),
            _ => data_sync::Vouch::UpdateApk { sum_url, size: update.size },
        };
        let release = self.available_releases.iter().find(|r| r.tag_name == version)?;
        let own_tag = format!("v{}", self.current_version.trim_start_matches('v'));
        let own = self.available_releases.iter().find(|r| r.tag_name == own_tag);
        let release_file = |name: &str| format!("https://github.com/Shaostoul/Humanity/releases/download/{own_tag}/{name}");
        let job = data_sync::PlanJob {
            tag: version.to_string(),
            running: self.current_version.clone(),
            vouch,
            data_manifest_url: Some(data_manifest_url),
            update_apk_url: Some(update.browser_download_url.clone()),
            // The running version's own signed manifest, to compare programs: from the list when it is
            // there, else at its fixed address on the release.
            own_manifest_url: Some(own.and_then(|r| find_asset_url(&r.assets, MANIFEST_NAME)).unwrap_or_else(|| release_file(MANIFEST_NAME))),
            own_sig_url: Some(own.and_then(|r| find_asset_url(&r.assets, MANIFEST_SIG_NAME)).unwrap_or_else(|| release_file(MANIFEST_SIG_NAME))),
            root: humanity_core::storage::data_dir().parent().map(std::path::Path::to_path_buf).unwrap_or_default(),
            skip_world: true,
            keys: humanity_protocol::release_signature::embedded_pubkeys(),
            whole_apk_size: phone::apk_assets(&release.assets).map_or(0, |(apk, _)| apk.size),
        };
        Some(job)
    }

    /// The smaller update planned for `version`, when it has one.
    fn plan_of(&self, version: &str) -> Option<&data_sync::Plan> {
        match &self.plan {
            PlanState::Done(v, Some(plan)) if v == version && self.smaller_refused.as_deref() != Some(version) => Some(plan),
            _ => None,
        }
    }

    /// The size the line names for the version offered: what its smaller update downloads, when it
    /// has one (2026-11-28: the changed files and the program alone, or the files alone), else the
    /// whole APK's.
    pub fn offer_size(&self) -> u64 {
        match &self.state {
            UpdateState::Available { version, asset_size, .. } => self.plan_of(version).map_or(*asset_size, data_sync::Plan::bytes),
            _ => 0,
        }
    }

    /// Whether the version offered downloads only what changed ([`Self::offer_size`]).
    pub fn offer_is_smaller(&self) -> bool {
        matches!(&self.state, UpdateState::Available { version, .. } if self.plan_of(version).is_some())
    }

    /// Whether the size named for the version offered is the most it downloads rather than what it
    /// will (2026-12-04, BUG-460): on a phone whose release carries the smaller update's parts, before a
    /// download plans it (planning fetches the data manifest and reads the app's files, so it waits for
    /// a download that is really going to happen). The line then says "up to" the whole APK's size.
    pub fn offer_up_to(&self) -> bool {
        match &self.state {
            UpdateState::Available { version, .. } => self.plan_of(version).is_none() && !self.whole_why.as_ref().is_some_and(|(v, _)| v == version) && self.smaller_parts(version).is_some(),
            _ => false,
        }
    }

    /// Why the version offered or downloading on a phone takes the whole APK, when it does: the key of
    /// a plain sentence for the line's small print (2026-12-04, BUG-460: until then the line named the
    /// whole size and never said why). `None` when it takes only what changed or may still (planned when
    /// its download starts), and when the line already says why (the smaller route could not be fetched
    /// from this network, `smaller_fell_back`).
    pub fn whole_reason(&self) -> Option<&'static str> {
        if self.target != UpdateTarget::Phone {
            return None;
        }
        let version = match &self.state {
            UpdateState::Available { version, .. } | UpdateState::Downloading { version, .. } => version,
            _ => return None,
        };
        if self.smaller_fell_back.as_ref().is_some_and(|(v, _)| v == version) || self.plan_of(version).is_some() {
            return None;
        }
        if self.smaller_refused.as_deref() == Some(version.as_str()) {
            return Some("app_update.whole_refused");
        }
        if let Some((_, key)) = self.whole_why.as_ref().filter(|(v, _)| v == version) {
            return Some(key);
        }
        self.smaller_parts(version).is_none().then_some("app_update.whole_no_parts")
    }

    /// Whether the version waiting is a release of files only: nothing to install, its files moved in
    /// at the next start ([`phone::Waiting::FilesOnly`]).
    pub fn waiting_files_only(&self) -> bool {
        matches!(&self.state, UpdateState::Ready { version } if self.target == UpdateTarget::Phone && (self.android.waiting)(version) == Some(phone::Waiting::FilesOnly))
    }

    /// The release check of `version` on a thread ([`phone::vet`]): the release's signed manifest
    /// fetched and checked, before anything large is downloaded by itself and before any install.
    fn start_release_check(&mut self, version: &str) {
        self.release_check = ReleaseCheck::Running(version.to_string());
        let Some(release) = self.available_releases.iter().find(|r| r.tag_name == version) else {
            // No entry for this version in the release list (the batch critic's third look,
            // 2026-11-28): whether it carries a signed manifest is unknown, not "none", so it is
            // tried again in a minute and nothing installs without the hash on a guess.
            let why = humanity_core::i18n::tf("app_update.why.not_in_github", &[("version", &version)]);
            self.reply().send(UpdateMsg::Checked(version.to_string(), phone::Vetted::Unreachable(why)));
            return;
        };
        let manifest_url = find_asset_url(&release.assets, MANIFEST_NAME);
        let sig_url = find_asset_url(&release.assets, MANIFEST_SIG_NAME);
        let (reply, vet, ver) = (self.reply(), self.android.vet, version.to_string());
        std::thread::spawn(move || {
            let vetted = vet(&ver, manifest_url.as_deref(), sig_url.as_deref());
            reply.send(UpdateMsg::Checked(ver, vetted));
        });
    }

    /// Whether something kept with the settings changed on its own since the last call (a signed
    /// record seen, [`Self::signed_seen`]): the frame then saves the settings (frame_hud_voice.rs).
    pub fn take_unsaved(&mut self) -> bool {
        std::mem::take(&mut self.unsaved)
    }

    /// Close on the line saying an update's files could not all be put in place.
    pub fn dismiss_unfinished(&mut self) {
        self.files_unfinished = None;
    }

    /// Close on the "Updated to" line.
    pub fn dismiss_updated(&mut self) {
        self.updated_to = None;
        // Its notes too (whats_new.rs): shown once, until Close.
        self.whats_new = None;
        self.whats_new_open = false;
        if let Some(dir) = self.updates_folder() {
            whats_new::forget(&dir);
        }
    }

    /// Where this app keeps what an update brings: the phone's updates folder (phone.rs), or the
    /// desktop's ([`desktop_updates_folder`]).
    fn updates_folder(&self) -> Option<PathBuf> {
        match self.target {
            UpdateTarget::Phone => phone::folder(),
            UpdateTarget::Desktop => desktop_updates_folder(),
        }
    }

    /// A desktop's swap to `version`, which a hold came after (it has not run): the exe before it goes
    /// back (way_back.rs `hold`), and the files and notes kept for it go.
    fn undo_desktop_swap(&mut self, version: &str) {
        match way_back::hold(&self.place, false) {
            Ok(()) => {
                log::warn!("Updater: {version} was held back after it was put in place; the version you had is back in its place");
                self.in_place.set(None);
            }
            Err(e) => log::warn!("Updater: {version} was held back after it was put in place, and it could not be undone ({e}); the next start rolls it back"),
        }
        if let Some(dir) = desktop_updates_folder() {
            data_sync::discard_staging(&dir, version);
            whats_new::forget(&dir);
        }
    }

    /// What syncing a release's files on this desktop needs (desktop.rs `sync`), or None: a phone, or a
    /// data folder that is not the game's own (a source tree's: [`desktop_updates_folder`]).
    fn desktop_job(&self, version: &str) -> Option<desktop::Job> {
        self.available_releases.iter().any(|r| r.tag_name == version).then(|| self.files_job(version, self.world_files == "yes")).flatten()
    }

    /// [`Self::desktop_job`] for `version`, also when the release list does not show it (its files at
    /// their addresses on the release host): for the download of the files an update left out.
    fn files_job(&self, version: &str, fetch_never_had: bool) -> Option<desktop::Job> {
        if self.target != UpdateTarget::Desktop {
            return None;
        }
        let updates = desktop_updates_folder()?;
        let root = updates.parent()?.to_path_buf();
        let tag = format!("v{}", version.trim_start_matches('v'));
        let release = self.available_releases.iter().find(|r| r.tag_name == tag);
        let running = self.current_version.trim_start_matches('v').to_string();
        let releases = "https://github.com/Shaostoul/Humanity/releases/download".to_string();
        let on_host = |name: &str| format!("{releases}/{tag}/{name}");
        let asset = |name: &str| release.and_then(|r| r.assets.iter().find(|a| a.name == name));
        // The release's data archive, for when its files cannot come one by one (desktop.rs).
        let archive_name = format!("HumanityOS-data-{tag}.tar.gz");
        let data_name = format!("data-manifest-{tag}.json");
        let archive_url = asset(&archive_name).map_or_else(|| on_host(&archive_name), |a| a.browser_download_url.clone());
        Some(desktop::Job {
            archive_urls: download_urls(&tag, &archive_name, &archive_url),
            archive_size: asset(&archive_name).map_or(0, |a| a.size),
            data_manifest_url: Some(asset(&data_name).map_or_else(|| on_host(&data_name), |a| a.browser_download_url.clone())),
            tag,
            releases,
            root,
            updates,
            sources: vec![data_sync::SOURCE.to_string()],
            running,
            fetch_never_had,
            ask_above: choices::large_download().ask_above_bytes,
        })
    }

    /// The files an update left out, when the line offers them: an offer the person has not answered, or
    /// answered Not now for an older release's set (asked again only when a newer release comes), or the
    /// download of them under way or just ended, until Close. Never while they said yes.
    pub fn left_out_on_line(&self) -> bool {
        if self.target != UpdateTarget::Desktop || self.left_out_closed {
            return false;
        }
        match (&self.left_out_step, &self.left_out) {
            (LeftOutStep::Downloading(_) | LeftOutStep::Done | LeftOutStep::Failed(_), _) => true,
            (LeftOutStep::Idle, Some(lo)) => match self.world_files.as_str() {
                "yes" => false,
                answer => answer.strip_prefix("not_now:").map_or(true, |said_for| is_newer(&lo.version, said_for)),
            },
            _ => false,
        }
    }

    /// Not now on the files an update left out: the program keeps updating by itself, those files stay
    /// out, Settings offers them again, and the line asks again only for a newer release's set. Kept with
    /// the settings.
    pub fn not_now_left_out(&mut self) {
        if let Some(lo) = &self.left_out {
            self.world_files = format!("not_now:{}", lo.version);
            self.unsaved = true;
        }
    }

    /// Close on the line after the download of the files left out ended.
    pub fn close_left_out(&mut self) {
        self.left_out_closed = true;
        if self.left_out_step == LeftOutStep::Done {
            self.left_out_step = LeftOutStep::Idle;
        }
    }

    /// Download on the files an update left out (the line or Settings): the person's yes, kept with the
    /// settings (every update fetches them from now on, like any other file), and the files of the
    /// release that left them out fetched now on a thread, each checked against that release's signed
    /// record, staged for its program so the next start moves them in ([`left_out_download`]).
    pub fn download_left_out(&mut self) {
        let Some(lo) = self.left_out.clone() else { return };
        if matches!(self.left_out_step, LeftOutStep::Downloading(_)) {
            return;
        }
        self.world_files = "yes".into();
        self.unsaved = true;
        self.left_out_closed = false;
        let target = self.left_out_target(&lo);
        let Some(job) = self.files_job(&target, true) else {
            self.left_out_step = LeftOutStep::Failed(humanity_core::i18n::t("app_update.why.folder_not_ours").into());
            return;
        };
        let tag = job.tag.clone();
        let release = self.available_releases.iter().find(|r| r.tag_name == tag);
        let on_host = |name: &str| format!("{}/{tag}/{name}", job.releases);
        let manifest_url = release.and_then(|r| find_asset_url(&r.assets, MANIFEST_NAME)).unwrap_or_else(|| on_host(MANIFEST_NAME));
        let sig_url = release.and_then(|r| find_asset_url(&r.assets, MANIFEST_SIG_NAME)).unwrap_or_else(|| on_host(MANIFEST_SIG_NAME));
        let keys = humanity_protocol::release_signature::embedded_pubkeys();
        self.left_out_step = LeftOutStep::Downloading(0.0);
        let reply = self.reply();
        std::thread::spawn(move || {
            let done = left_out_download(&job, &manifest_url, &sig_url, &keys, &reply);
            reply.send(UpdateMsg::LeftOutDone(done));
        });
    }

    /// Whose files the download of the files left out `lo` goes into: the release that left them out, or
    /// the version that runs next when it is newer (the one downloading or waiting to start, else this
    /// one), never an older one (2026-11-30, the critic's eighth look: during an update's download it took
    /// the running version, whose staging then discarded the update's own files;
    /// desktop_tests.rs `the_files_left_out_go_to_the_release_that_left_them_out`).
    fn left_out_target(&self, lo: &desktop::LeftOut) -> String {
        let next = match &self.state {
            UpdateState::Ready { version } | UpdateState::Downloading { version, .. } if self.target == UpdateTarget::Desktop => version.clone(),
            _ => self.current_version.clone(),
        };
        let (lo_v, next_v) = (lo.version.trim_start_matches('v'), next.trim_start_matches('v'));
        if is_newer(lo_v, next_v) { lo_v.to_string() } else { next_v.to_string() }
    }

    /// The version now running is held back (a desktop): the version before it, kept since the swap
    /// (desktop.rs `old_exe`), goes back in its place for the next start, and the line offers Restart.
    /// Not after a swap of this run: the exe kept then is the held one running, and the version in place
    /// is the newer one that starts next.
    fn roll_back_running(&mut self) {
        if self.target != UpdateTarget::Desktop || self.rolled_back.is_some() || self.in_place.get().is_some() {
            return;
        }
        match way_back::hold(&self.place, true) {
            Ok(()) => {
                log::warn!("Updater: v{} was held back by the project while it ran; the version before it is back in its place", self.current_version);
                self.rolled_back = Some(self.current_version.clone());
                // The files its update moved in go back at the next start, before anything reads them.
                if let Some(dir) = desktop_updates_folder() {
                    data_sync::mark_put_back(&dir, &self.current_version);
                }
            }
            Err(e) => log::warn!("Updater: v{} is held back, but the version before it cannot be put back ({e})", self.current_version),
        }
    }

    /// Close on the line saying a held version was rolled back.
    pub fn dismiss_rolled_back(&mut self) {
        self.rolled_back = None;
    }

    /// Close on the line saying the person's edited files were kept.
    pub fn dismiss_kept(&mut self) {
        self.files_kept = None;
    }

    /// Whether this is a developer's build, which never updates by itself (Settings says so).
    pub fn is_dev_build(&self) -> bool {
        self.target == UpdateTarget::Desktop && self.dev_build
    }

    /// The desktop's Install by itself (desktop.rs, 2026-11-29): a version offered is downloaded,
    /// checked and put in place by itself, and starts the next time HumanityOS opens (it never restarts
    /// by itself); never in a developer's build, never a version the person said Not now to or that is
    /// held back, and with "Only while charging" only on the charger. A download that stopped waits its
    /// turn ([`Self::next_network_check`], the wait doubling).
    fn settle_desktop(&mut self) {
        if self.target != UpdateTarget::Desktop || self.install_mode != InstallMode::ByItself || self.dev_build {
            return;
        }
        let UpdateState::Available { version, .. } = &self.state else { return };
        let version = version.clone();
        if self.held.as_deref() == Some(version.as_str()) || !self.may_install(&version) {
            return;
        }
        let now = std::time::Instant::now();
        if self.next_network_check.is_some_and(|t| now < t) {
            return;
        }
        if !self.charging_allows() {
            self.next_network_check = Some(now + NETWORK_RECHECK);
            self.say(&version, "app_update.offer_charging", String::new(), false);
            return;
        }
        log::info!("Updater: {version} found; downloading it by itself");
        self.note = None;
        self.download_desktop(&version, true);
    }

    /// What keeping a release's notes needs on its download's thread ([`keep_notes`]).
    fn notes_job(&self, version: &str) -> NotesJob {
        let release = self.available_releases.iter().find(|r| r.tag_name == version);
        NotesJob {
            body: release.map(|r| r.body.clone()).unwrap_or_default(),
            url: release.and_then(|r| find_asset_url(&r.assets, whats_new::NOTES_NAME)),
            folder: self.updates_folder(),
        }
    }

    /// At start, on a phone: the version the last hand-off to Android installed, said once on the
    /// line ([`phone::take_updated`]).
    pub fn take_updated_at_start(&mut self) {
        // A release of files only moved in at this start (data_sync.rs) says "Updated to" too.
        let files = phone::folder().and_then(|dir| data_sync::take_updated(&dir));
        self.updated_to = phone::take_updated(&self.current_version).or(files);
        self.files_unfinished = self.updates_folder().and_then(|dir| data_sync::take_unfinished(&dir));
        // The notes kept when this version downloaded (whats_new.rs); on a desktop they are also how a
        // start knows an update made it (its exe swapped and started), so it says "Updated to" there too.
        self.whats_new = self.updates_folder().and_then(|dir| whats_new::take(&dir, &self.current_version));
        self.files_kept = self.updates_folder().and_then(|dir| data_sync::take_kept(&dir));
        // What the last update left out (desktop.rs `LeftOut`): still offered after a restart.
        if self.target == UpdateTarget::Desktop {
            self.left_out = self.updates_folder().and_then(|dir| desktop::left_out_of(&dir));
        }
        // A version held back by a hold this app read before (config.json `update_holds`) never runs on:
        // the version before it goes back in its place (desktop.rs `roll_back`), and its files were not
        // moved in (desktop.rs `commit_at_start`).
        if self.target == UpdateTarget::Desktop && hold::held(&self.holds, &self.current_version).is_some() {
            self.roll_back_running();
            // Left at once for the version before it (leave_held_at_start), with nothing said of it.
            self.restart_at_start = self.rolled_back.is_some();
            self.whats_new = None;
        }
        if self.target == UpdateTarget::Desktop && self.updated_to.is_none() {
            self.updated_to = self.whats_new.as_ref().map(|w| w.version.clone());
        }
        // Sessions of the app's own left from an earlier run (a failed hand-off, or the app ended
        // between streaming and handing over) cannot install but each holds a whole APK: dropped.
        // One handed over is left alone: it may be waiting for the person (phone.rs `clear`).
        if self.target == UpdateTarget::Phone {
            (self.android.clear)();
        }
    }

    /// At start, right after [`Self::take_updated_at_start`] (engine_boot.rs): a held version this start
    /// rolled back is left at once for the version before it, now back in its place
    /// ([`Self::restart_into_update`]), so a held version never runs on (the critic's third look,
    /// 2026-11-29). Never in a developer's build or a rig's (desktop.rs `dev_build`). Answers whether the
    /// app should quit now.
    pub fn leave_held_at_start(&mut self) -> bool {
        if !std::mem::take(&mut self.restart_at_start) || desktop::dev_build() {
            return false;
        }
        log::warn!("Updater: v{} is held back by the project; restarting into the version before it", self.current_version);
        self.restart_into_update();
        true
    }

    /// A desktop's Restart to apply (Settings > Updates and the update line): start the swapped-in
    /// exe once this one has closed; the caller then asks the app to quit.
    pub fn restart_into_update(&self) {
        // In two parts the exe stays, and what it starts with waits until this program has ended (unless the exe was
        // just replaced by a version from before there were two, which knows of no waiting: the way below).
        #[cfg(windows)]
        if self.place.parts().is_some() && matches!(humanity_first::pack::of(&self.place.exe), Ok(Some(_))) {
            let mut next = std::process::Command::new(&self.place.exe);
            next.env(humanity_first::AFTER_ENV, std::process::id().to_string());
            next.envs(restart_focus(self.relaunch_behind, self.relaunch_quiet).map(|name| (name, "1")));
            if let Err(e) = next.spawn() {
                log::error!("Updater: the new version could not be started ({e}); it starts the next time HumanityOS opens");
            }
            return;
        }
        // Read the restart target from restart_target.txt (written
        // before the binary swap) to get the correct exe path.
        let target = read_restart_target(&self.place.exe);
        humanity_core::debug::push_debug(format!("Updater: restart target = {}", target.display()));
        log::info!("Restarting from: {}", target.display());

        #[cfg(target_os = "windows")]
        {
            // Use a batch script to wait for this process to exit
            // before launching the new binary. This avoids the race
            // where the old process hasn't fully released the exe.
            match create_restart_script(&target, self.relaunch_behind, self.relaunch_quiet) {
                Ok(bat) => {
                    humanity_core::debug::push_debug(format!("Updater: launching restart script {}", bat.display()));
                    use std::os::windows::process::CommandExt;
                    let _ = std::process::Command::new("cmd")
                        .args(["/C", &bat.to_string_lossy()])
                        .creation_flags(0x00000008) // DETACHED_PROCESS
                        .spawn();
                }
                Err(e) => {
                    // Fallback: try direct spawn if batch script fails
                    humanity_core::debug::push_debug(format!("Updater: batch script failed ({}), trying direct spawn", e));
                    log::warn!("Updater: batch script failed: {}", e);
                    let _ = std::process::Command::new(&target).spawn();
                }
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = std::process::Command::new(&target).spawn();
        }
    }

    /// The step of the line Not now hides ([`Self::hide_offer`]): an offer, a version downloaded and
    /// waiting, or a stopped download, each of one version. `None` for a step Not now does not hide
    /// (a download under way, or nothing to say).
    fn line_step(&self) -> Option<String> {
        match &self.state {
            UpdateState::Available { version, .. } => Some(format!("offer {version}")),
            UpdateState::Ready { version } => Some(format!("ready {version}")),
            UpdateState::Failed { version, .. } => Some(format!("failed {version}")),
            _ => None,
        }
    }

    /// Not now on the update line: hide this step of it until the next start (2026-11-28: the
    /// waiting and the stopped steps too; before, only an offer could be hidden, so a tester with a
    /// downloaded, not installed update had the line on every page for the whole run). Settings >
    /// Updates still shows it, and Install there still installs it when the person taps it.
    pub fn hide_offer(&mut self) {
        if let Some(step) = self.line_step() {
            self.offer_hidden = Some(step);
        }
        // Not now means not now: an offered or waiting version neither downloads nor installs by
        // itself for the rest of this run (2026-11-28, the batch critic).
        if let Some(version) = self.offered_or_waiting() {
            self.held = Some(version.to_string());
        }
    }

    /// Whether the update line shows: each step the person has not said Not now to (an offer, a
    /// version waiting for Install, a stopped download), a download under way, and "Updated to" after
    /// a start that an update made. A failed check does not show there (Settings says it): a phone
    /// offline at start is not news on every page.
    pub fn offer_shown(&self) -> bool {
        match &self.state {
            UpdateState::Downloading { .. } => true,
            // A held version rolled back says so in every step (update_offer.rs).
            _ if self.rolled_back.is_some() => true,
            UpdateState::Available { .. } | UpdateState::Ready { .. } | UpdateState::Failed { .. } => self.offer_hidden != self.line_step(),
            UpdateState::Idle | UpdateState::Checking | UpdateState::UpToDate | UpdateState::Error(_) => {
                self.updated_to.is_some() || self.files_unfinished.is_some() || self.files_kept.is_some() || self.held_shown().is_some()
            }
        }
    }

    /// The statement holding back a release newer than the one this app runs, for the line ("held
    /// back: why"), until the person closes it this run. The newest such.
    pub fn held_shown(&self) -> Option<&humanity_protocol::release_hold::ReleaseHold> {
        if self.held_closed {
            return None;
        }
        self.newest_held()
    }

    /// The newest statement holding back a release newer than the one this app runs (Settings >
    /// Updates says it whatever the line's Close).
    pub fn newest_held(&self) -> Option<&humanity_protocol::release_hold::ReleaseHold> {
        let installed = self.installed_version();
        self.holds
            .iter()
            .filter(|h| h.held && is_newer(&h.version, &installed))
            .max_by(|a, b| if is_newer(&a.version, &b.version) { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less })
    }

    /// Close on the line saying a version was held back (for this run).
    pub fn dismiss_held(&mut self) {
        self.held_closed = true;
    }

    /// Whether `version` may be offered, downloaded or installed: not held back by a statement this
    /// app has read and remembered, and no hold of it waiting to be read (hold.rs).
    pub fn may_install(&self, version: &str) -> bool {
        let v = version.trim_start_matches('v');
        hold::held(&self.holds, v).is_none() && !self.holds_pending.iter().any(|p| p == v)
    }

    /// Read the holds the release list shows, of releases newer than this one, on a thread (normally
    /// there are none, and nothing is fetched). Until they answer, those releases wait.
    fn read_holds(&mut self) {
        // Every listed release's, older ones too: the desktop's version picker can install an older
        // release, and a held one must never be installable from it (2026-11-29, the critic). Nothing
        // is forgotten: a hold is a few lines kept with the settings, and bad releases are rare.
        self.last_hold_read = std::time::Instant::now();
        let listed = hold::listed(&self.available_releases);
        self.holds_pending = listed.iter().map(|(v, _, _)| v.clone()).collect();
        if listed.is_empty() {
            return;
        }
        let (reply, reader) = (self.reply(), self.hold_reader);
        std::thread::spawn(move || reply.send(UpdateMsg::Holds(reader(listed))));
    }

    /// A release of files only waiting for the next start (phone::Waiting::FilesOnly): its hold read
    /// afresh on a thread, and when nothing holds it the mark of that read written beside its files
    /// (data_sync.rs `mark_gated`), which the next start requires before it moves them in; held, the
    /// statement comes back and the files are dropped (2026-11-29, the critic's second look). Run when
    /// the person leaves the app (Android often ends it then) and on the hourly read.
    fn regate_files_only(&mut self) {
        if !self.waiting_files_only() {
            return;
        }
        let UpdateState::Ready { version } = &self.state else { return };
        let Some(folder) = phone::folder() else { return };
        let (reply, gate, ver) = (self.reply(), self.hold_gate, version.clone());
        std::thread::spawn(move || {
            if gate_on_thread(gate, &ver, &reply) == hold::Gate::Go {
                data_sync::mark_gated(&folder, &ver, data_sync::now_secs());
            }
        });
    }

    /// The hourly read of the holds while a version is offered, downloading, waiting or stopped (the
    /// regular check, which reads them with the release list, runs only while nothing is): the
    /// release list fetched on a thread for its listed holds alone, the updater's step left as it is.
    fn refresh_holds(&mut self) {
        self.last_hold_read = std::time::Instant::now();
        self.regate_files_only();
        let (reply, feed, reader) = (self.reply(), self.feed, self.hold_reader);
        std::thread::spawn(move || {
            if let Ok(releases) = feed() {
                let listed = hold::listed(&releases);
                if !listed.is_empty() {
                    reply.send(UpdateMsg::Holds(reader(listed)));
                }
                reply.send(UpdateMsg::Listed(releases));
            }
        });
    }

    /// The release list the hourly read of the holds fetched ([`Self::refresh_holds`]), kept as the
    /// list while it still names the version at hand, so that version sees what its release carries
    /// now (the smaller update's parts, a signed manifest added since); then a version found with no
    /// signed manifest is checked again if its release carries one now ([`Self::recheck_unsigned`]).
    /// The updater's step is left as it is.
    fn listed(&mut self, releases: Vec<ReleaseInfo>) {
        let at_hand = match &self.state {
            UpdateState::Available { version, .. } | UpdateState::Downloading { version, .. } | UpdateState::Ready { version } | UpdateState::Failed { version, .. } => Some(version.clone()),
            _ => None,
        };
        if at_hand.is_some_and(|v| !releases.iter().any(|r| r.tag_name == v)) {
            return;
        }
        self.available_releases = releases;
        self.recheck_unsigned();
    }

    /// A version whose release check found no signed manifest ([`phone::Vetted::NoManifest`]) is
    /// checked again once the release list shows its release carrying one (2026-12-04, BUG-460): until
    /// then that first answer stood for the whole run, so a manifest added after the release came out
    /// went unseen by a phone that had already looked. What that answer put on the line (installs by
    /// asking, and why) goes with it; the new check says its own. Nothing installs by itself meanwhile:
    /// that needs the signed hash, which only a finished check can give ([`Self::signed_hash`]).
    fn recheck_unsigned(&mut self) {
        let ReleaseCheck::Done(v, phone::Vetted::NoManifest) = &self.release_check else { return };
        let release = self.available_releases.iter().find(|r| r.tag_name == *v);
        if !release.is_some_and(|r| find_asset_url(&r.assets, MANIFEST_NAME).is_some() && find_asset_url(&r.assets, MANIFEST_SIG_NAME).is_some()) {
            return;
        }
        let v = v.clone();
        log::info!("Updater: {v}'s release carries a signed manifest now; checking it again");
        self.release_check = ReleaseCheck::None;
        self.next_release_check = None;
        const UNSIGNED_NOTES: [&str; 4] = ["app_update.offer_unverified", "app_update.fallback_unverified", "app_update.suspect_offer", "app_update.suspect_unsigned"];
        if self.note.as_ref().is_some_and(|(nv, key, _)| *nv == v && UNSIGNED_NOTES.contains(key)) {
            self.note = None;
            if self.ask_this_time.as_deref() == Some(v.as_str()) {
                self.ask_this_time = None;
            }
        }
    }

    /// What reading the listed holds came to: a statement that checks out is remembered (and saved
    /// with the settings); one that does not holds nothing; one that could not be read keeps its
    /// release waiting until the next check reads it again. Then the holds are obeyed.
    fn holds_read(&mut self, reads: Vec<(String, hold::Read)>) {
        for (version, read) in reads {
            match read {
                hold::Read::Checked(statement) => {
                    log::info!(
                        "Updater: v{version} {} by a statement signed with the release keys{}",
                        if statement.held { "is held back" } else { "has its hold lifted" },
                        if statement.reason.is_empty() { String::new() } else { format!(": {}", statement.reason) }
                    );
                    self.holds_pending.retain(|p| *p != version);
                    if hold::remember(&mut self.holds, statement) {
                        self.unsaved = true;
                    }
                }
                hold::Read::Invalid(why) => {
                    log::warn!("Updater: v{version} carries a hold that does not check out, so it holds nothing: {why}");
                    self.holds_pending.retain(|p| *p != version);
                }
                hold::Read::Unreachable(why) => {
                    log::info!("Updater: v{version}'s hold could not be read ({why}); it waits until the next check reads it");
                    if !self.holds_pending.contains(&version) {
                        self.holds_pending.push(version.clone());
                    }
                }
                hold::Read::NoHold => self.holds_pending.retain(|p| *p != version),
            }
        }
        self.obey_holds();
    }

    /// A version offered, downloading, waiting or stopped that may no longer be installed: what was
    /// downloaded of it is deleted on a phone (a download under way, when it ends), and what is offered
    /// is worked out again, passing it over. A desktop's exe already swapped in (Ready) is swapped back
    /// (desktop.rs `undo_swap`), and a held version already running is rolled back (desktop.rs
    /// `roll_back`, its files at the next start): the exe a swap replaced and the copies its files
    /// replaced are kept until the next update replaces them (the critic's third and fourth looks,
    /// 2026-11-29: before, a hold read after the swap, and then one published after a first clear read,
    /// was too late).
    fn obey_holds(&mut self) {
        // On a phone, whatever was downloaded of a held release goes, whatever the updater's step: it
        // will never be installed (phone::discard; nothing on a desktop, which has no such folder).
        if self.target == UpdateTarget::Phone {
            let installed = self.installed_version();
            for h in self.holds.iter().filter(|h| h.held && is_newer(&h.version, &installed)) {
                if (self.android.waiting)(&h.version).is_some() {
                    log::warn!("Updater: v{} was held back after it was downloaded: deleted, never installed", h.version);
                    phone::discard(&h.version);
                }
            }
        }
        // The version now running held back (a desktop): the version before it goes back in its place.
        if self.target == UpdateTarget::Desktop && hold::held(&self.holds, &self.current_version).is_some() {
            self.roll_back_running();
        }
        // Only a statement that holds the version deletes or throws anything away. A hold that could
        // not be read (pending) blocks the offer, the download and the hand-off until it is read, and
        // deletes nothing (2026-11-29, the critic's second look: one timed-out read deleted a finished
        // download of up to 169 MB).
        let held = |v: &str| hold::held(&self.holds, v).is_some();
        let version = match &self.state {
            UpdateState::Available { version, .. } | UpdateState::Ready { version } | UpdateState::Failed { version, .. } => version.clone(),
            UpdateState::Downloading { version, .. } => {
                if held(version) {
                    self.discard_when_done = Some(version.clone());
                }
                return;
            }
            _ => {
                self.evaluate_update();
                return;
            }
        };
        if matches!(self.state, UpdateState::Ready { .. }) {
            // Waiting: kept unless held (a pending hold blocks Install through may_install).
            if !held(&version) {
                return;
            }
            match self.target {
                UpdateTarget::Phone => phone::discard(&version),
                // A desktop's swap the hold came after is undone (the critic's third look, 2026-11-29:
                // the held version ran at the next start): the exe before it goes back, and the
                // files staged for it go.
                UpdateTarget::Desktop => self.undo_desktop_swap(&version),
            }
            self.note = None;
        }
        // Offered or stopped, or a held one dropped: the list is worked out again (a held or pending
        // version is passed over; a lifted one offered again).
        self.evaluate_update();
    }

    /// Poll for background thread results. Call once per frame.
    /// Returns true if an update just became available (for toast notifications).
    pub fn poll(&mut self) -> bool {
        let mut became_available = false;

        if self.works_at.is_some_and(|at| std::time::Instant::now() >= at) {
            self.works_at = None;
            way_back::works(&self.place, &self.current_version, false);
        }

        // Auto-check on the interval "How often" names (an hour by default; none when it looks only at
        // start), while "Look for updates" is on. A failed check is tried again then too (2026-11-27):
        // before, one failure (a phone offline at start) ended the looking for the rest of the run.
        if matches!(self.state, UpdateState::Idle | UpdateState::UpToDate | UpdateState::Error(_))
            && self.check_interval.is_some_and(|every| self.last_check.elapsed() >= every)
            && self.channel != UpdateChannel::Disabled
        {
            self.check_now();
        }
        // The holds, once an hour in EVERY step, also while a version is offered, downloading,
        // waiting or stopped (2026-11-29, the critic: the release list above is read only while
        // nothing is, so a hold published meanwhile went unseen until after the install).
        if self.channel != UpdateChannel::Disabled
            && self.last_hold_read.elapsed() >= self.hold_read_every
            && !matches!(self.state, UpdateState::Idle | UpdateState::Checking | UpdateState::UpToDate | UpdateState::Error(_))
        {
            self.refresh_holds();
        }

        // Collect messages from background thread first, then process
        let mut messages = Vec::new();
        while let Ok(msg) = self.rx.try_recv() {
            messages.push(msg);
        }
        for msg in messages {
            match msg {
                // A check's answer that comes once a download has started (Check now, then Install on a
                // version in Settings): its list and holds are kept, the download goes on (BUG-713: a
                // second one started into the same file).
                UpdateMsg::Releases(releases) if matches!(self.state, UpdateState::Downloading { .. }) => {
                    self.listed(releases);
                    self.read_holds();
                }
                UpdateMsg::Releases(releases) => {
                    self.available_releases = releases;
                    self.recheck_unsigned();
                    self.read_holds();
                    let was_available = matches!(&self.state, UpdateState::Available { .. });
                    self.evaluate_update();
                    if !was_available && matches!(&self.state, UpdateState::Available { .. }) {
                        became_available = true;
                    }
                }
                UpdateMsg::DownloadProgress(p) => {
                    if let UpdateState::Downloading { ref version, .. } = self.state {
                        self.state = UpdateState::Downloading {
                            version: version.clone(),
                            progress: p,
                        };
                    }
                }
                UpdateMsg::FilesSkipped(ver, why) => self.files_skipped = Some((ver, why)),
                UpdateMsg::LeftOut(lo) => {
                    // A newer offer is shown again, whatever was closed before.
                    if self.left_out.as_ref().map_or(true, |old| old.version != lo.version) {
                        self.left_out_closed = false;
                    }
                    self.left_out = Some(lo);
                }
                UpdateMsg::LeftOutProgress(p) => {
                    if matches!(self.left_out_step, LeftOutStep::Downloading(_)) {
                        self.left_out_step = LeftOutStep::Downloading(p);
                    }
                }
                UpdateMsg::LeftOutDone(done) => match done {
                    Ok(()) => {
                        self.left_out_step = LeftOutStep::Done;
                        self.left_out = None;
                    }
                    Err(e) => {
                        log::warn!("Updater: the files left out could not be downloaded ({e})");
                        self.left_out_step = LeftOutStep::Failed(e);
                    }
                },
                UpdateMsg::Applied(ver) => {
                    // A desktop whose files could not come: the line says they stayed as they were.
                    // A desktop whose data folder is not its own to change: its files are left as they are.
                    self.note = self.files_skipped.take().filter(|(v, _)| self.target == UpdateTarget::Desktop && *v == ver).map(|(v, why)| (v, "app_update.ready_desktop_files_skipped", why));
                    if self.note.is_none() && self.target == UpdateTarget::Desktop && self.files_left_alone {
                        self.note = Some((ver.clone(), "app_update.ready_desktop_files_left_alone", String::new()));
                    }
                    self.state = UpdateState::Ready { version: ver };
                    self.retry_failures = 0;
                    self.smaller_fell_back = None;
                    if self.discard_when_done.take().is_some() {
                        self.obey_holds();
                    }
                }
                UpdateMsg::Error(e) if matches!(self.state, UpdateState::Downloading { .. }) => log::info!("Updater: a check failed ({e}); the download goes on"),
                UpdateMsg::Error(e) => {
                    // What waits (a phone's checked download, a desktop's update in place) still does.
                    self.evaluate_update();
                    if !matches!(self.state, UpdateState::Ready { .. }) {
                        self.state = UpdateState::Error(e);
                    }
                }
                UpdateMsg::Failed(key, detail) => {
                    // Only a download under way stops; an older one's reply is old news.
                    let UpdateState::Downloading { version, .. } = &self.state else {
                        log::info!("Updater: an earlier download's stop came after the updater moved on: {detail}");
                        continue;
                    };
                    let version = version.clone();
                    if key == phone::PAUSED_KEY {
                        // A download by itself stopped because the phone moved onto mobile data:
                        // offered again, waiting for Wi-Fi, where it continues from the part kept.
                        log::info!("Updater: the download of {version} stopped on mobile data; it waits for Wi-Fi");
                        self.evaluate_update();
                        self.next_network_check = Some(std::time::Instant::now() + NETWORK_RECHECK);
                        self.say(&version, "app_update.offer_metered", String::new(), false);
                        continue;
                    }
                    if key == phone::UNPLUGGED_KEY {
                        // A download by itself stopped because the charger came out ("Only while
                        // charging"): offered again, waiting for the charger, where it continues from
                        // the part kept.
                        log::info!("Updater: the download of {version} stopped off the charger; it waits for it");
                        self.evaluate_update();
                        self.next_network_check = Some(std::time::Instant::now() + NETWORK_RECHECK);
                        self.say(&version, "app_update.offer_charging", String::new(), false);
                        continue;
                    }
                    if self.downloading_by_itself && key == "app_update.failed_download" {
                        // A download by itself whose connection stayed down (fetch.rs rode out the
                        // short drops): nobody asked for it, so it waits and continues from the part
                        // kept in a minute rather than stopping with Try again (2026-11-28).
                        let wait = NETWORK_RECHECK.saturating_mul(1u32 << self.retry_failures.min(6)).min(RETRY_MAX);
                        self.retry_failures += 1;
                        log::info!("Updater: the download of {version} by itself stopped ({detail}); it continues in {} s", wait.as_secs());
                        self.evaluate_update();
                        self.next_network_check = Some(std::time::Instant::now() + wait);
                        self.say(&version, "app_update.offer_interrupted", detail, false);
                        continue;
                    }
                    log::warn!("Updater: the download of {version} stopped: {detail}");
                    // A changed file that did not match, or an update APK whose certificate is not the
                    // installed app's (BUG-460): Try again takes the whole APK this run.
                    if key == "app_update.file_mismatch" || key == phone::UPDATE_APK_REFUSED_KEY {
                        self.smaller_refused = Some(version.clone());
                    }
                    self.state = UpdateState::Failed { version, key, detail };
                }
                UpdateMsg::Checked(ver, vetted) => {
                    if self.release_check == ReleaseCheck::Running(ver.clone()) {
                        log::info!("Updater: the release check of {ver}: {vetted:?}");
                        if matches!(vetted, phone::Vetted::Signed(_)) && !self.signed_seen {
                            // Kept on the device from now on (config.json `update_signed_seen`;
                            // the frame saves the settings when it takes this, take_unsaved).
                            self.signed_seen = true;
                            self.unsaved = true;
                        }
                        self.release_check = ReleaseCheck::Done(ver, vetted);
                    }
                }
                UpdateMsg::Handed(ver, by_itself, result) => self.handed(ver, by_itself, result),
                UpdateMsg::Holds(reads) => self.holds_read(reads),
                UpdateMsg::Listed(releases) => self.listed(releases),
                UpdateMsg::Planned(ver, planned) => {
                    if self.plan == PlanState::Running(ver.clone()) {
                        let plan = match planned {
                            Ok(plan) => {
                                if plan.is_none() {
                                    self.whole_why = Some((ver.clone(), "app_update.whole_most_changed"));
                                }
                                plan
                            }
                            Err(why) => {
                                // The whole APK then, as before: it is checked on its own.
                                log::warn!("Updater: {ver}'s smaller update could not be planned ({why}); the whole APK it is");
                                self.whole_why = Some((ver.clone(), "app_update.whole_unplanned"));
                                None
                            }
                        };
                        if let Some(p) = &plan {
                            log::info!("Updater: {ver}'s smaller update: {} changed files ({} bytes){}", p.files.len(), p.file_bytes, if p.apk.is_some() { " and the program alone" } else { ", no program (a release of files only)" });
                            // The downloading line names what is really downloading.
                            if matches!(&self.state, UpdateState::Downloading { version, .. } if *version == ver) {
                                self.download_size = p.bytes();
                            }
                        }
                        self.plan = PlanState::Done(ver, plan);
                    }
                }
                UpdateMsg::SmallerFailed(ver, why) => {
                    // The whole APK is downloading instead, on the same thread; this run does not try
                    // the smaller route for this version again, and the line says so.
                    self.smaller_refused = Some(ver.clone());
                    self.smaller_fell_back = Some((ver.clone(), why));
                    let whole = self.available_releases.iter().find(|r| r.tag_name == ver).and_then(|r| phone::apk_assets(&r.assets)).map(|(apk, _)| apk.size);
                    if let (UpdateState::Downloading { version, .. }, Some(size)) = (&self.state, whole) {
                        if *version == ver {
                            self.download_size = size;
                        }
                    }
                }
                UpdateMsg::Withdrawn(ver) => {
                    // The download found the release held back as it started (hold.rs `gate`; the
                    // statement came just before this, and is remembered): nothing more of it.
                    if matches!(&self.state, UpdateState::Downloading { version, .. } if *version == ver) {
                        self.discard_when_done = None;
                        if self.target == UpdateTarget::Phone {
                            phone::discard(&ver);
                        }
                        self.note = None;
                        self.evaluate_update();
                    }
                }
            }
        }

        // Android's answer about a session it was handed, when it gives one.
        if self.awaiting_android {
            if let Some(answer) = (self.android.answer)() {
                self.answered(answer);
            }
        }
        // "Install by itself": the release check, then a download on its own where the network
        // allows it (on a phone; the desktop and "Ask me first" wait for Download).
        self.settle_by_itself();
        // The desktop's Install by itself (desktop.rs).
        self.settle_desktop();

        became_available
    }

    /// Compare available releases against current version and channel preference.
    fn evaluate_update(&mut self) {
        // A desktop's update in place waits for the next start, whatever the list says: forgotten, it was
        // downloaded again (BUG-713). A held one is undone ([`Self::obey_holds`]) and passed over here.
        if let Some(version) = self.in_place.get().filter(|v| hold::held(&self.holds, v.trim_start_matches('v')).is_none()) {
            self.state = UpdateState::Ready { version };
            return;
        }
        // Once the operator's release-signing keys are embedded, only ever
        // OFFER a release that carries a signed manifest asset — so an unsigned
        // release (a not-yet-signed publish, or a stray/malicious tag) is simply
        // invisible to auto-update rather than erroring. The download path still
        // verifies the signature as the authoritative gate (defense in depth).
        // Until provisioning, every release is eligible (legacy behaviour).
        //
        // The phone (2026-11-27) offers a release only when it carries the APK and its checksum
        // (phone::apk_assets): a desktop-only release, an asset release or one whose APK is not
        // attached yet offers nothing. The signed manifest lists the desktop binaries only, so it
        // is not asked for there; the APK is checked against its checksum and by Android's
        // same-key rule (phone.rs, "What protects what").
        let require_manifest = humanity_protocol::release_signature::embedded_pubkeys().is_provisioned();
        let target_kind = self.target;
        let eligible = |r: &ReleaseInfo| -> bool {
            !r.prerelease
                && !r.draft
                && self.may_install(&r.tag_name)
                && match target_kind {
                    UpdateTarget::Desktop => !require_manifest || find_asset_url(&r.assets, MANIFEST_NAME).is_some(),
                    UpdateTarget::Phone => phone::apk_assets(&r.assets).is_some(),
                }
        };
        // "Look for updates" decides only whether the app looks by itself (check_at_start, poll):
        // a check made anyway (Check now, which looks once while it is off) offers what it found.
        // Before 2026-11-27 a check while it was off always said "up to date".
        let target_version = self
            .available_releases
            .iter()
            .find(|r| eligible(r))
            .map(|r| r.tag_name.clone());

        let target = match target_version {
            Some(v) => v,
            None => {
                self.state = UpdateState::UpToDate;
                return;
            }
        };

        let target_clean = target.trim_start_matches('v');
        if !is_newer(target_clean, &self.installed_version()) {
            self.state = UpdateState::UpToDate;
            return;
        }

        // Find the release info
        if let Some(release) = self.available_releases.iter().find(|r| r.tag_name == target) {
            let asset = match self.target {
                UpdateTarget::Desktop => find_platform_asset(&release.assets),
                UpdateTarget::Phone => phone::apk_assets(&release.assets).map(|(apk, _)| apk),
            };
            if let Some(asset) = asset {
                // A phone already holding this version's checked download (Android may have closed
                // the app while the person allowed installs) goes straight to Install.
                if self.target == UpdateTarget::Phone && (self.android.waiting)(&target).is_some() {
                    self.state = UpdateState::Ready { version: target };
                    return;
                }
                // One the person went back from is offered as after Not now: in Settings, for them to choose,
                // and neither on the line nor by itself.
                let left = self.went_back.as_ref().is_some_and(|r| r.version == target_clean);
                self.state = UpdateState::Available {
                    version: target,
                    download_url: asset.browser_download_url.clone(),
                    release_notes: release.body.clone(),
                    asset_size: asset.size,
                };
                if left {
                    self.hide_offer();
                }
            } else {
                self.state = UpdateState::Error(humanity_core::i18n::t("app_update.why.no_binary").to_string());
            }
        } else {
            self.state = UpdateState::Error(humanity_core::i18n::tf("app_update.why.not_in_releases", &[("version", &target)]));
        }
    }

    /// Get list of all available versions for the version picker UI.
    /// Returns: (tag, published_date, is_current).
    pub fn available_versions(&self) -> Vec<(String, String, bool)> {
        let current = format!("v{}", self.current_version);
        self.available_releases
            .iter()
            .filter(|r| !r.draft)
            .map(|r| {
                let is_current = current == r.tag_name;
                (r.tag_name.clone(), r.published_at.clone(), is_current)
            })
            .collect()
    }

    /// Clean up `.old` files from previous updates. Call once on startup.
    pub fn cleanup_old_versions() {
        // The phone keeps its downloaded updates in its own folder: half-downloaded ones and those
        // not newer than this version go (phone::stale); its exe is not ours to touch.
        if UpdateTarget::this_build() == UpdateTarget::Phone {
            phone::clean_up(env!("CARGO_PKG_VERSION"));
            return;
        }
        Self::cleanup_desktop_leftovers(&Place::here());
    }

    /// [`Self::cleanup_old_versions`] of the desktop's program at `place`.
    fn cleanup_desktop_leftovers(place: &Place) {
        // A download's part of a version not newer than this one (2026-11-28, fetch.rs): it was
        // installed, or it is older. A newer one stays, so its download continues where it stopped.
        // In two parts the exe's own folder is looked in as well: an update from before there were two
        // left its part there.
        for of in [place, &Place::whole(&place.exe)] {
            let prefix = desktop_part_prefix(of);
            for entry in std::fs::read_dir(downloads(of)).into_iter().flatten().flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if fetch::part_version(&name, &prefix, "").is_some_and(|v| !is_newer(v, env!("CARGO_PKG_VERSION"))) {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
        // The exe the last swap replaced (crates/humanity-first, whole.rs `old_exe`) is KEPT until the next swap replaces it
        // (the critic's third and fourth looks, 2026-11-29: deleted here, and then once the new version's
        // first hold read came back clear, a hold published later had nothing to go back to). A held
        // version put aside at an earlier start (`roll_back` there) goes.
        let held = desktop::held_exe(&place.exe);
        if held.exists() {
            match std::fs::remove_file(&held) {
                Ok(()) => log::info!("Cleaned up a held version: {}", held.display()),
                Err(e) => log::warn!("Failed to clean up {}: {}", held.display(), e),
            }
        }
    }
}

/// What a phone download needs on its thread ([`phone_download`]).
#[cfg(feature = "native")]
struct PhoneDownload {
    ver: String,
    /// The whole APK's addresses: GitHub's, then each of the project's servers ([`download_urls`]).
    apk_urls: Vec<String>,
    sum_url: String,
    whole_size: u64,
    folder: PathBuf,
    /// A smaller update planned earlier this run, used as it is.
    planned: Option<data_sync::Plan>,
    /// What planning one needs, when the release offers a smaller update and none is planned yet.
    job: Option<data_sync::PlanJob>,
    /// Where the changed files are fetched ([`data_sync::SOURCE`]; a test's loopback server).
    sources: Vec<String>,
    plan_fn: fn(&data_sync::PlanJob) -> Result<Option<data_sync::Plan>, String>,
    /// Reads an update APK's certificate and the data manifest inside it ([`phone::inspect`]; a test's
    /// stand-in), for a smaller update vouched for by the update APK itself (`Vouch::UpdateApk`).
    inspect_fn: data_sync::Inspect,
    gate_fn: HoldGate,
    metered: fn() -> bool,
    /// A download by itself with mobile data not allowed: Android is asked every few megabytes
    /// whether the phone is still off mobile data, and the download stops cleanly when it is not.
    watch_network: bool,
    /// A download by itself with "Only while charging" on: asked every few megabytes whether the
    /// phone is still charging, and the download stops cleanly when it is not (2026-11-29).
    charging: Option<fn() -> bool>,
    /// Its notes, kept for What's new once it is in (whats_new.rs), and the SHA-256 the signed
    /// manifest names for the signed ones.
    notes: NotesJob,
    notes_sha: Option<String>,
}

/// The phone's download, on its own thread: the release's hold read afresh (hold.rs `gate`), the
/// smaller update planned when the release offers one (only now that a download is really going to
/// happen), then the changed files and the program alone, or the whole APK; a smaller route that
/// cannot be fetched from this network falls back to the whole APK at once (2026-11-29, the critic).
/// Every answer goes back through `reply`.
#[cfg(feature = "native")]
fn phone_download(d: PhoneDownload, reply: &Reply) {
    let PhoneDownload { ver, apk_urls, sum_url, whole_size, folder, planned, job, sources, plan_fn, inspect_fn, gate_fn, metered, watch_network, charging, notes, notes_sha } = d;
    // The release's hold, read afresh before anything downloads (hold.rs `gate`).
    match gate_on_thread(gate_fn, &ver, reply) {
        hold::Gate::Go => {}
        hold::Gate::Held(_) => return reply.send(UpdateMsg::Withdrawn(ver)),
        hold::Gate::Wait(why) => return reply.send(UpdateMsg::Failed("app_update.failed_download", humanity_core::i18n::tf("app_update.why.hold_unread", &[("why", &why)]))),
    }
    let smaller = planned.or_else(|| {
        let job = job?;
        let plan = plan_fn(&job);
        reply.send(UpdateMsg::Planned(ver.clone(), plan.clone()));
        plan.ok().flatten()
    });
    let size = smaller.as_ref().map_or(whole_size, data_sync::Plan::bytes);
    // The bar moves by whole percents: one message (and one frame) per percent, not per chunk.
    let (shown, asked_at, unplugged) = (std::cell::Cell::new(-1i32), std::cell::Cell::new(0u64), std::cell::Cell::new(false));
    let progress = |p: f32, size: u64| {
        let pct = (p * 100.0) as i32;
        if pct != shown.get() {
            shown.set(pct);
            reply.send(UpdateMsg::DownloadProgress(p));
        }
        let done = (p.clamp(0.0, 1.0) as f64 * size as f64) as u64;
        if (watch_network || charging.is_some()) && done >= asked_at.get() + NETWORK_RECHECK_BYTES {
            asked_at.set(done);
            // Off the charger with "Only while charging" on: stop cleanly, the part kept.
            if charging.is_some_and(|plugged_in| !plugged_in()) {
                unplugged.set(true);
                return false;
            }
            return !watch_network || !metered();
        }
        true
    };
    let done = match &smaller {
        Some(plan) => match data_sync::download_with(plan, &ver, &folder, &sources.iter().map(String::as_str).collect::<Vec<_>>(), inspect_fn, &mut |p| progress(p, size)) {
            // The smaller route could not be fetched (GitHub's raw file host refused or
            // unreachable from this network, a school or work filter, a country's): the whole
            // APK, from the release-asset host, checked on its own, right away (the critic,
            // 2026-11-29: until then such a network never updated and asked every minute).
            // Only when the release-asset host answers while the raw file host does not (a filter on
            // one host); a connection that is simply down is a drop like any other, retried later
            // from the parts kept, the smaller route still chosen (2026-11-29, the critic's second
            // look: a Wi-Fi drop sent the next try to the whole 169 MB APK).
            Err(phone::Refusal::Download(why)) if !reaches(&sum_url) => Err(phone::Refusal::Download(why)),
            Err(phone::Refusal::Download(why)) => {
                log::warn!("Updater: {ver}'s changed files could not be fetched ({why}); downloading the whole APK instead");
                reply.send(UpdateMsg::SmallerFailed(ver.clone(), why));
                shown.set(-1);
                asked_at.set(0);
                phone::download_apk(&apk_urls, &sum_url, &folder, &ver, whole_size, &mut |p| progress(p, whole_size)).map(|_| ())
            }
            other => other,
        },
        None => phone::download_apk(&apk_urls, &sum_url, &folder, &ver, whole_size, &mut |p| progress(p, whole_size)).map(|_| ()),
    };
    // A release of files only is moved in at a later start with no network: its hold is read again
    // now that its files are in, and the mark of that read written beside them (data_sync.rs
    // `mark_gated`; a start moves them in only with a fresh mark and no kept hold).
    if done.is_ok() && smaller.as_ref().is_some_and(|p| p.apk.is_none()) {
        match gate_on_thread(gate_fn, &ver, reply) {
            hold::Gate::Go => data_sync::mark_gated(&folder, &ver, data_sync::now_secs()),
            hold::Gate::Held(_) => return reply.send(UpdateMsg::Withdrawn(ver)),
            hold::Gate::Wait(why) => log::info!("Updater: {ver}'s hold could not be read after its files arrived ({why}); they wait for the next read"),
        }
    }
    if done.is_ok() {
        keep_notes(&notes, &ver, notes_sha);
    }
    match done {
        Ok(()) => reply.send(UpdateMsg::Applied(ver)),
        // Stopped because the charger came out, not for mobile data (the same clean stop).
        Err(phone::Refusal::OnMobileData) if unplugged.get() => reply.send(UpdateMsg::Failed(phone::UNPLUGGED_KEY, String::new())),
        Err(r) => reply.send(UpdateMsg::Failed(r.words_key(), r.detail())),
    }
}

/// Where a release's big file `name` of release `tag` may come from, in order (2026-11-29, "our own
/// servers"): `first`, its address on GitHub, then each of the project's servers
/// (data/updater/mirrors.json). WHY GITHUB FIRST: its CDN is free and fast worldwide, and the project's
/// one server is a single machine on a small budget, so it carries what GitHub cannot (a filtered
/// network, an outage); trust plays no part in the order, since every byte is checked against the
/// release's signed manifest whichever host served it.
#[cfg(feature = "native")]
fn download_urls(tag: &str, name: &str, first: &str) -> Vec<String> {
    std::iter::once(first.to_string()).chain(choices::mirrors().iter().map(|m| m.url_of(tag, name))).collect()
}

/// Whether `url` answers at all (any HTTP answer, a refusal included; not a connection that fails):
/// the probe that tells a filtered host from a network that is down ([`phone_download`]).
#[cfg(feature = "native")]
fn reaches(url: &str) -> bool {
    use crate::net::http::RequestExt;
    match crate::net::http::get(url).header("User-Agent", "HumanityOS-Updater").within(std::time::Duration::from_secs(20)).call() {
        // An answer of any kind: the host is reached. No answer: it is not.
        Ok(_) | Err(ureq::Error::StatusCode(_)) => true,
        Err(_) => false,
    }
}

/// Fetch releases from GitHub API.
#[cfg(feature = "native")]
fn fetch_releases() -> Result<Vec<ReleaseInfo>, String> {
    let url = "https://api.github.com/repos/Shaostoul/Humanity/releases?per_page=20";

    let response = fetch::agent().get(url)
        .header("User-Agent", "HumanityOS-Updater")
        .header("Accept", "application/vnd.github.v3+json")
        .call()
        .map_err(|e| humanity_core::i18n::tf("app_update.why.http", &[("error", &e)]))?;

    let body = response
        .into_body().read_to_string()
        .map_err(|e| humanity_core::i18n::tf("app_update.why.read", &[("error", &e)]))?;

    parse_feed(&body)
}

/// GitHub's release list (the JSON the feed answers with) as releases.
#[cfg(feature = "native")]
fn parse_feed(body: &str) -> Result<Vec<ReleaseInfo>, String> {
    serde_json::from_str(body).map_err(|e| humanity_core::i18n::tf("app_update.why.parse", &[("error", &e)]))
}

/// The desktop binary this build updates itself with, by its exact published name
/// (.github/workflows/build-desktop.yml `asset_name`): `None` for a platform no release carries.
///
/// EXACT NAMES (2026-11-28, the batch critic): this used to take the first asset whose name CONTAINED
/// the platform's pattern ("linux-x64"), which also matches the server's `HumanityOS-relay-linux-x64`
/// (and `-relay-linux-arm64` beside it soon). It worked only because GitHub lists assets in
/// alphabetical order. A raw binary, never an archive (`.tar.gz`, `.zip`): the updater writes what it
/// downloads straight into the exe's place, and an archive there is a corrupt "binary" (BUG-034).
#[cfg(feature = "native")]
fn desktop_asset_name() -> Option<&'static str> {
    if cfg!(target_os = "windows") {
        Some("HumanityOS-windows-x64.exe")
    } else if cfg!(target_os = "macos") {
        Some(if cfg!(target_arch = "aarch64") { "HumanityOS-macos-arm64" } else { "HumanityOS-macos-x64" })
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("HumanityOS-linux-x64")
    } else {
        None
    }
}

/// The asset named exactly `name` in a release's list.
#[cfg(feature = "native")]
fn find_desktop_asset<'a>(assets: &'a [ReleaseAsset], name: &str) -> Option<&'a ReleaseAsset> {
    assets.iter().find(|a| a.name == name)
}

/// The desktop binary for this platform in a release's assets ([`desktop_asset_name`]).
#[cfg(feature = "native")]
fn find_platform_asset(assets: &[ReleaseAsset]) -> Option<&ReleaseAsset> {
    find_desktop_asset(assets, desktop_asset_name()?)
}

/// Minimum acceptable binary size (1 MB). Anything smaller is almost certainly
/// a corrupt or incomplete download.
#[cfg(feature = "native")]
const MIN_BINARY_SIZE: u64 = 1_048_576;

/// The signed release manifest + its detached signature, uploaded as release
/// assets alongside the binaries. The updater fetches these to verify a
/// download before installing it (audit 2026-06-12 CRITICAL fix).
#[cfg(feature = "native")]
const MANIFEST_NAME: &str = "release-manifest.json";
#[cfg(feature = "native")]
const MANIFEST_SIG_NAME: &str = "release-manifest.json.sig.json";

/// Find a release asset's download URL by exact filename.
#[cfg(feature = "native")]
fn find_asset_url(assets: &[ReleaseAsset], exact_name: &str) -> Option<String> {
    assets
        .iter()
        .find(|a| a.name == exact_name)
        .map(|a| a.browser_download_url.clone())
}

/// Fetch a small asset (manifest / signature) fully into memory.
#[cfg(feature = "native")]
fn http_get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let resp = fetch::agent().get(url)
        .header("User-Agent", "HumanityOS-Updater")
        .call()
        .map_err(|e| humanity_core::i18n::tf("app_update.why.http", &[("error", &e)]))?;
    // At most a mebibyte, one byte more to tell (the batch critic's third look, 2026-11-28): a
    // manifest or its signature is a few kilobytes, and an answer of any size was read whole into
    // memory, as the phone's checksum read is capped (phone.rs `SUM_MAX_BYTES`).
    let mut buf = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(resp.into_body().into_reader(), SMALL_ASSET_MAX_BYTES + 1), &mut buf)
        .map_err(|e| humanity_core::i18n::tf("app_update.why.read_small", &[("error", &e)]))?;
    if buf.len() as u64 > SMALL_ASSET_MAX_BYTES {
        return Err(humanity_core::i18n::tf("app_update.why.too_large", &[("url", &url), ("bytes", &SMALL_ASSET_MAX_BYTES)]));
    }
    Ok(buf)
}

/// The most [`http_get_bytes`] reads: a release manifest or its signature is a few kilobytes.
#[cfg(feature = "native")]
const SMALL_ASSET_MAX_BYTES: u64 = 1024 * 1024;

/// Why a desktop's download stopped ([`download_and_apply`]): the line's words by key, and the technical
/// detail shown small under them. Only `app_update.failed_download` (the connection) and the charger's
/// stop are tried again by Install by itself; every other key is final for that release (the critic's
/// third look, 2026-11-29: a release whose bytes did not match its signed record was fetched whole again
/// every few minutes, forever, under the words "the connection dropped").
#[cfg(feature = "native")]
#[derive(Debug)]
struct Fail {
    key: &'static str,
    detail: String,
}

#[cfg(feature = "native")]
impl Fail {
    fn new(key: &'static str, detail: impl Into<String>) -> Self {
        Fail { key, detail: detail.into() }
    }
}

/// A plain error is the connection's: tried again later.
#[cfg(feature = "native")]
impl From<String> for Fail {
    fn from(detail: String) -> Self {
        Fail::new("app_update.failed_download", detail)
    }
}

/// Try a program once, and say why it does not run here (trial.rs `trial`; a test's own).
#[cfg(feature = "native")]
type Trial = fn(&std::path::Path, Option<&str>, &str) -> Result<(), String>;

/// What a desktop's download needs on its own thread ([`download_and_apply`]).
#[cfg(feature = "native")]
struct DesktopDownload {
    /// The release (`v0.1600.8`) and its program's file name on the release.
    version: String,
    asset_name: String,
    /// Where the program may come from, in order: GitHub, then the project's servers ([`download_urls`]).
    urls: Vec<String>,
    /// Its size on GitHub's list (the signed record's, when there is one, wins).
    size: u64,
    /// The release's signed manifest and its signature, when the release carries them.
    manifest_url: Option<String>,
    sig_url: Option<String>,
    /// The release keys the manifest is checked with (the compiled-in ones; a test's own).
    keys: humanity_protocol::release_signature::SigningPubkeys,
    /// The program to replace.
    place: Place,
    /// The version put in place earlier in this run, if any: it waits there, so the exe kept beside it is
    /// the program now running (BUG-714). Set here as this one goes in.
    in_place: InPlace,
    /// A download by itself with "Only while charging" on: asked at each whole percent whether this
    /// computer is still plugged in; it stops cleanly, its part kept, when it is not.
    charging: Option<fn() -> bool>,
    /// A download by itself with tries left ([`FILES_TRIES`]): files that could not be fetched this time
    /// stop it, to be tried again later, rather than the program installing without them.
    files_must_come: bool,
    gate: HoldGate,
    /// How the version is tried once before it goes in (trial.rs); None for one not newer than the version
    /// running, which may not know what is asked of it.
    trial: Option<Trial>,
    /// The version running, which this one replaces, for the way back (way_back.rs).
    current: String,
    notes: NotesJob,
    /// The release's changed files (desktop.rs `sync`), when this desktop takes them.
    files: Option<desktop::Job>,
}

/// Download a binary and replace the running executable, with the release's changed files staged first
/// (desktop.rs `sync`). Reports progress via the channel. On success, the exe has been swapped out and
/// a restart (or the next start) launches the new version.
#[cfg(feature = "native")]
fn download_and_apply(d: &DesktopDownload, reply: &Reply) -> Result<(), Fail> {
    use humanity_protocol::release_signature as rs;
    let version = d.version.as_str();
    // The release's hold, read afresh before anything downloads and again before the exe is swapped
    // (hold.rs `gate`, the critic's first finding of 2026-11-29: a desktop left at an offer for days
    // swapped in a release held meanwhile).
    match gate_on_thread(d.gate, version, reply) {
        hold::Gate::Go => {}
        hold::Gate::Held(_) => return Err(HELD_BACK.to_string().into()),
        hold::Gate::Wait(why) => return Err(humanity_core::i18n::tf("app_update.why.hold_unread", &[("why", &why)]).into()),
    }
    humanity_core::debug::push_debug(format!("Updater: starting download of {} from {:?}", d.asset_name, d.urls));
    let folder = downloads(&d.place);
    // The bytes arrive in a part file named for the version, which is the file that goes in place once it
    // is whole and checked: each version has a file of its own (2026-11-28, fetch.rs). A download that
    // stopped (a dropped connection, the app closed) continues where it stopped on the next try, also
    // after a restart, and a part of another version is never continued into this one. A start
    // deletes the parts of versions not newer than the one running (cleanup_old_versions).
    let part_path = folder.join(format!("{}{}.part", desktop_part_prefix(&d.place), version.trim_start_matches('v')));

    // ── SIGNATURE VERIFICATION (audit 2026-06-12, the CRITICAL fix). ──
    // With the release keys embedded in this build, the release MUST carry a valid hybrid-signed
    // manifest (Ed25519 + Dilithium3, both must verify) whose recorded SHA-256 for THIS artifact matches
    // the bytes downloaded; otherwise the download is deleted and nothing installs, so a GitHub or
    // release compromise cannot push code to people. Without embedded keys (a build made before the
    // keys existed) it installs unverified, with a loud warning.
    // The record is read and CHECKED before anything big downloads (2026-11-29, the critic's third
    // look): a record that does not check out, or does not list this program, costs no download and
    // is final for the release, and the size it names caps what any server may send.
    let signed: Option<rs::ReleaseManifest> = if d.keys.is_provisioned() {
        let (Some(murl), Some(surl)) = (d.manifest_url.as_deref(), d.sig_url.as_deref()) else {
            return Err(Fail::new("app_update.release_record_invalid", humanity_core::i18n::tf("app_update.why.no_signed_beside", &[("version", &version)])));
        };
        let manifest_bytes = http_get_bytes(murl).map_err(|e| humanity_core::i18n::tf("app_update.why.manifest_not_fetched", &[("error", &e)]))?;
        let sig_bytes = http_get_bytes(surl).map_err(|e| humanity_core::i18n::tf("app_update.why.signature_not_fetched", &[("error", &e)]))?;
        let invalid = |e: String| Fail::new("app_update.release_record_invalid", e);
        let sig: rs::ManifestSignature = serde_json::from_slice(&sig_bytes).map_err(|e| invalid(humanity_core::i18n::tf("app_update.why.signature_malformed", &[("error", &e)])))?;
        rs::verify_manifest_bytes_with(&manifest_bytes, &sig, &d.keys).map_err(|e| invalid(humanity_core::i18n::tf("app_update.why.manifest_invalid", &[("error", &e)])))?;
        let listed: rs::ReleaseManifest = serde_json::from_slice(&manifest_bytes).map_err(|e| invalid(humanity_core::i18n::tf("app_update.why.manifest_malformed", &[("error", &e)])))?;
        if listed.version.trim_start_matches('v') != version.trim_start_matches('v') {
            return Err(invalid(humanity_core::i18n::tf("app_update.why.manifest_other", &[("listed", &listed.version), ("version", &version)])));
        }
        if !listed.artifacts.iter().any(|a| a.name == d.asset_name) {
            return Err(Fail::new("app_update.release_not_listed", humanity_core::i18n::tf("app_update.why.manifest_lacks", &[("version", &version), ("file", &d.asset_name)])));
        }
        Some(listed)
    } else {
        humanity_core::debug::push_debug("Updater: WARNING release-signing keys not provisioned; installing UNVERIFIED (legacy).".to_string());
        log::warn!("Updater: release-signing not provisioned; installing without signature verification.");
        None
    };
    // The program's entry in the checked record: its hash, and its size, which caps what any server
    // may send (a server is trusted for nothing: fetch.rs stops one that sends more).
    let artifact = signed.as_ref().and_then(|m| m.artifacts.iter().find(|a| a.name == d.asset_name));
    let size = artifact.map_or(d.size, |a| a.size);

    // One download at a time from here until its program is in (BUG-715). One that waited for its turn
    // finds the same version in place already when that is what the one before it did.
    let (_turn, waited) = fetch::turn(&folder.join(d.place.exe.file_name().unwrap_or_default()))?;
    if waited && artifact.is_some_and(|a| is_in_place(&d.place, version, a)) {
        log::info!("Updater: another download put {version} in place meanwhile");
        d.in_place.set(Some(version.to_string()));
        return Ok(());
    }

    // The bar moves by whole percents: one message and one frame per percent. With "Only while
    // charging" on for a download by itself, whether the charger is still in is asked at the first call
    // and then at most every CHARGER_EVERY, whatever the percent (2026-11-29, the critic's fourth look:
    // asked only when the percent moved, a host after a stopped one repeated the same percent and went
    // on unasked).
    let (shown, asked, unplugged) = (std::cell::Cell::new(-1i32), std::cell::Cell::new(None::<std::time::Instant>), std::cell::Cell::new(false));
    let progress = |p: f32| {
        let pct = (p.clamp(0.0, 1.0) * 100.0) as i32;
        if pct != shown.get() {
            shown.set(pct);
            reply.send(UpdateMsg::DownloadProgress(p));
        }
        if let Some(plugged_in) = d.charging {
            if asked.get().map_or(true, |at| at.elapsed() >= CHARGER_EVERY) {
                asked.set(Some(std::time::Instant::now()));
                if !plugged_in() {
                    unplugged.set(true);
                    return false;
                }
            }
        }
        true
    };
    let stopped = || Fail::new(phone::UNPLUGGED_KEY, String::new());

    // The release's files that changed, before the exe (desktop.rs `sync`, BUG-430): only with the
    // release's manifest checked above, only into this desktop's own folder, and before the exe so a
    // stopped sync costs nothing of it. Files that could not come this time stop a download by itself
    // with tries left (tried again later, like a dropped connection); otherwise the program updates
    // anyway and the line says so (FilesSkipped), and the next update catches them up.
    if let (Some(job), Some(listed)) = (&d.files, &signed) {
        match desktop::sync(job, listed, &mut |p| progress(p)) {
            desktop::Synced::Staged { files, kept } => {
                log::info!("Updater: {files} changed files of {version} are staged ({kept} of them over the person's own edit, kept)");
                // The files the install never had, left out for the person's yes (desktop.rs `LeftOut`):
                // offered, never holding the program back.
                if let Some(lo) = desktop::left_out_of(&job.updates).filter(|lo| lo.version == version.trim_start_matches('v')) {
                    reply.send(UpdateMsg::LeftOut(lo));
                }
            }
            desktop::Synced::Skipped { .. } if unplugged.get() => return Err(stopped()),
            desktop::Synced::Skipped { why, again: true } if d.files_must_come => {
                desktop::note_files_try(&job.updates, version);
                return Err(humanity_core::i18n::tf("app_update.why.files_not_fetched", &[("why", &why)]).into());
            }
            desktop::Synced::Skipped { why, .. } => {
                log::warn!("Updater: the changed files of {version} are not staged ({why}); its program updates anyway");
                reply.send(UpdateMsg::FilesSkipped(version.to_string(), why));
            }
        }
        shown.set(-1);
    }

    // Fetched into the part, whose hash is then the finished file's, read back (fetch.rs, shared with the
    // phone), from each address in turn, one part for all (fetch.rs `to_part_from`).
    let (mut from, mut whole_again) = (0usize, false);
    loop {
        // A failed fetch keeps its part, for the next try to continue.
        let (fetched, at) = match fetch::to_part_from(&d.urls[from..], &part_path, size, &mut |p| progress(p)) {
            Ok(got) => got,
            Err(_) if unplugged.get() => return Err(stopped()),
            Err(e) => return Err(e.into()),
        };
        humanity_core::debug::push_debug(format!("Updater: download complete, file size = {} bytes", fetched.size));
        if fetched.size < MIN_BINARY_SIZE {
            let msg = humanity_core::i18n::tf("app_update.why.too_small", &[("bytes", &fetched.size), ("least", &MIN_BINARY_SIZE)]);
            humanity_core::debug::push_debug(format!("Updater: {}", msg));
            let _ = std::fs::remove_file(&part_path);
            return Err(msg.into());
        }
        // The checked record names its hash: the finished file is that one, or nothing installs.
        let Some(artifact) = artifact else { break };
        if fetched.sha256.eq_ignore_ascii_case(&artifact.sha256) {
            humanity_core::debug::push_debug("Updater: release signature VERIFIED.".to_string());
            break;
        }
        let e = humanity_core::i18n::tf("app_update.why.hash_mismatch", &[("file", &d.asset_name), ("got", &fetched.sha256), ("listed", &artifact.sha256)]);
        let _ = std::fs::remove_file(&part_path);
        // Bytes left by an earlier try took part: they may be the fault (a file replaced on the server
        // meanwhile), so the file is fetched whole once before it is refused.
        if fetched.resumed && !whole_again {
            whole_again = true;
            log::warn!("Updater: the continued download of {version} does not match its signed record ({e}); fetching it whole once");
            continue;
        }
        // One server's other bytes refuse nothing while another address is left to ask.
        if from + at + 1 < d.urls.len() {
            log::warn!("Updater: {} served bytes of {version} that do not match its signed record ({e}); asking the next address", d.urls[from + at]);
            from += at + 1;
            continue;
        }
        humanity_core::debug::push_debug(format!("Updater: VERIFICATION FAILED: {e}"));
        return Err(Fail::new("app_update.not_signed_release", humanity_core::i18n::tf("app_update.why.verify_failed", &[("why", &e)])));
    }

    // In two parts, only the big part of the download goes in (crates/humanity-first): it is taken out of the
    // finished file just read back, its own SHA-256 checked. A version from before there were two has none, and
    // goes in as the whole file it is.
    let new = match d.place.parts() {
        Some(parts) => big_part(&part_path, version, parts).map_err(|e| Fail::new("app_update.swap_failed", e))?,
        None => None,
    };

    // Started once, to say its name and end (trial.rs): one that cannot run on this computer never takes the
    // place of one that does. What starts is the finished file just read back. Final, its checked download
    // kept, so Try again costs no download.
    if let Some(trial) = d.trial {
        let program = if new.is_some() { &d.place.exe } else { &part_path };
        trial(program, new.as_ref().map(|part| part.file.as_str()), version).map_err(|why| Fail::new("app_update.does_not_run", why))?;
        log::info!("Updater: {version} runs on this computer");
    }

    // The hold once more, right before the swap: the download may have taken minutes.
    swap_gate(d.gate, version, reply, &part_path)?;
    // THE CHECK THAT COUNTS: the finished file once more, the last thing before it goes in (that read of
    // the hold can take a minute), its hash and its size the signed record's (BUG-715). Anything else is
    // deleted and fetched again at the next try.
    if let Some(artifact) = artifact.filter(|a| !is_file_of(&part_path, a)) {
        let got = fetch::hash_and_size(&part_path).map_or_else(|e| e, |(sha256, _)| sha256);
        let _ = std::fs::remove_file(&part_path);
        return Err(humanity_core::i18n::tf("app_update.why.hash_mismatch", &[("file", &d.asset_name), ("got", &got), ("listed", &artifact.sha256)]).into());
    }
    // Apply the update by replacing the running executable. A swap that fails (a folder this account
    // may not write in) is not a dropped connection: final, with its checked download kept as the
    // part, so Try again costs no download.
    let updates = d.files.as_ref().map(|job| job.updates.clone());
    let went_in = match new {
        Some(part) => way_back::put_in_place(&d.place, version, &d.current, Some(part), updates).map(|()| {
            let _ = std::fs::remove_file(&part_path);
        }),
        None => whole_goes_in(&d.place, &part_path, version, d, updates),
    };
    went_in.map_err(|e| Fail::new("app_update.swap_failed", e))?;
    d.in_place.set(Some(version.to_string()));
    // Its notes, for What's new at the start of the new version (whats_new.rs): the signed ones when
    // the release's checked manifest lists them.
    keep_notes(&d.notes, version, signed.as_ref().and_then(whats_new::notes_sha256));

    Ok(())
}

/// What keeping a release's notes needs on its download's thread: the release's own notes from
/// GitHub's list, where its signed notes are when it carries them, and the updates folder to keep them
/// in (none: a developer's build, nothing kept).
#[cfg(feature = "native")]
#[derive(Debug, Clone, Default)]
struct NotesJob {
    body: String,
    url: Option<String>,
    folder: Option<PathBuf>,
}

/// Keep a downloaded release's notes for What's new (whats_new.rs): the signed notes when the release's
/// signed manifest names their SHA-256 (`signed_sha`) and the bytes fetched match it, else the
/// release's own notes from GitHub's list, marked unsigned.
#[cfg(feature = "native")]
fn keep_notes(job: &NotesJob, version: &str, signed_sha: Option<String>) {
    let Some(folder) = &job.folder else { return };
    let signed = signed_sha.zip(job.url.as_deref()).and_then(|(sha, url)| match http_get_bytes(url) {
        Ok(bytes) => whats_new::signed_notes(&bytes, &sha),
        Err(e) => {
            log::warn!("Updater: the signed notes of {version} could not be fetched ({e}); its notes from GitHub's list are kept");
            None
        }
    });
    match signed {
        Some(n) => whats_new::keep(folder, version, &n, true),
        None => whats_new::keep(folder, version, &job.body, false),
    }
}

/// The desktop's updates folder (2026-11-29): `updates` beside the data folder the game reads, as the
/// phone keeps one in its own folder, so a portable install keeps it beside the exe and an installed
/// one in the per-user folder. None where that data folder is not the game's own copy to change (a
/// source tree's, or one reached through a link: the data refresh's rule, storage/refresh.rs), so a
/// developer's build keeps nothing of an update.
#[cfg(feature = "native")]
pub fn desktop_updates_folder() -> Option<PathBuf> {
    updates_folder_for(&humanity_core::storage::data_dir())
}

/// [`desktop_updates_folder`] for the data folder `data`. Also None when a folder inside it, or the
/// assets folder beside it or a folder inside that, is a link (2026-11-29, the critic's fifth look: only
/// the data folder itself was asked, so an update staged files whose every move was then refused at a
/// link, in silence, and staged them again at every update); Settings and the update line say the
/// files are left as they are (`Updater::files_left_alone`).
#[cfg(feature = "native")]
pub fn updates_folder_for(data: &std::path::Path) -> Option<PathBuf> {
    if humanity_core::storage::refresh::why_left_alone(data, &[]).is_some() {
        return None;
    }
    let above = data.parent()?;
    let is_link = |p: &std::path::Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink());
    let assets = above.join("assets");
    let linked_inside = |dir: &std::path::Path| std::fs::read_dir(dir).into_iter().flatten().flatten().any(|e| is_link(&e.path()));
    if is_link(&assets) || linked_inside(data) || linked_inside(&assets) {
        return None;
    }
    Some(above.join("updates"))
}

/// Where a desktop's download is kept until it goes in: with the big parts when the program is in two, else beside
/// the exe.
#[cfg(feature = "native")]
fn downloads(place: &Place) -> &std::path::Path {
    place.parts().or(place.exe.parent()).unwrap_or(std::path::Path::new("."))
}

/// The big part of `version` packed in the download at `file`, taken out into `parts`; `None` for a version that is one
/// whole file.
#[cfg(feature = "native")]
fn big_part(file: &std::path::Path, version: &str, parts: &std::path::Path) -> Result<Option<humanity_first::Part>, String> {
    let Some(pack) = humanity_first::pack::of(file).map_err(|e| format!("{}: {e}", file.display()))? else { return Ok(None) };
    if pack.version != version.trim_start_matches('v') {
        return Err(humanity_core::i18n::tf("app_update.why.manifest_other", &[("listed", &pack.version), ("version", &version)]));
    }
    humanity_first::pack::take_out(file, &pack, parts).map(Some)
}

/// The whole program at `file` takes the exe's place, and what it replaced is written down for the way back from it.
/// In two parts that is a version from before there were two, picked by hand: the exe becomes that one file, and the
/// big parts go.
#[cfg(feature = "native")]
fn whole_goes_in(place: &Place, file: &std::path::Path, version: &str, d: &DesktopDownload, updates: Option<PathBuf>) -> Result<(), String> {
    let whole = Place::whole(&place.exe);
    if place.parts().is_some() {
        // The big parts may be on another disk than the exe, where a rename does not reach.
        let beside = place.exe.with_extension("exe.new");
        std::fs::copy(file, &beside).map_err(|e| format!("{}: {e}", beside.display()))?;
        apply_update(&place.exe, &beside, false)?;
        let _ = std::fs::remove_file(file);
        place.gone_whole();
    } else {
        apply_update(&place.exe, file, d.in_place.get().is_some())?;
    }
    if let Err(e) = way_back::put_in_place(&whole, version, &d.current, None, updates) {
        log::warn!("Updater: the record of this update was not kept ({e}); going back from it will not be offered");
    }
    Ok(())
}

/// Whether `version`, `artifact` in its signed record, is the one in place.
#[cfg(feature = "native")]
fn is_in_place(place: &Place, version: &str, artifact: &humanity_protocol::release_signature::ManifestArtifact) -> bool {
    if place.parts().is_none() {
        return is_file_of(&place.exe, artifact);
    }
    place.read().is_some_and(|r| {
        let (runs, part) = r.runs();
        runs == version.trim_start_matches('v') && part.is_some_and(|part| place.check(part, true).is_ok())
    })
}

/// Whether the file at `path` is `artifact`, the signed record's: its size and its SHA-256, read from the
/// disk.
#[cfg(feature = "native")]
fn is_file_of(path: &std::path::Path, artifact: &humanity_protocol::release_signature::ManifestArtifact) -> bool {
    fetch::hash_and_size(path).is_ok_and(|(sha256, size)| size == artifact.size && sha256.eq_ignore_ascii_case(&artifact.sha256))
}

/// The desktop's hold read once more right before its exe is swapped ([`download_and_apply`]): held,
/// the download is deleted; unreadable, it is KEPT as the part file, which the next try
/// judges by its hash as it is, with nothing fetched again (2026-11-29, the critic's second look: an
/// unreadable read deleted a finished download).
#[cfg(feature = "native")]
fn swap_gate(gate: HoldGate, version: &str, reply: &Reply, part: &std::path::Path) -> Result<(), String> {
    match gate_on_thread(gate, version, reply) {
        hold::Gate::Go => Ok(()),
        hold::Gate::Held(_) => {
            let _ = std::fs::remove_file(part);
            Err(HELD_BACK.to_string())
        }
        hold::Gate::Wait(why) => Err(humanity_core::i18n::tf("app_update.why.hold_unread_kept", &[("why", &why)])),
    }
}

/// The download of the files an update left out ([`Updater::download_left_out`]), on its own thread:
/// the release's signed record read and checked (both signatures, its version that release), then its
/// files synced with the ones the install never had (desktop.rs `sync`), staged for its program.
#[cfg(feature = "native")]
fn left_out_download(job: &desktop::Job, manifest_url: &str, sig_url: &str, keys: &humanity_protocol::release_signature::SigningPubkeys, reply: &Reply) -> Result<(), String> {
    use humanity_protocol::release_signature as rs;
    if !keys.is_provisioned() {
        return Err(humanity_core::i18n::t("app_update.why.no_keys_files").into());
    }
    let manifest = http_get_bytes(manifest_url).map_err(|e| humanity_core::i18n::tf("app_update.why.record_not_fetched", &[("error", &e)]))?;
    let sig_bytes = http_get_bytes(sig_url).map_err(|e| humanity_core::i18n::tf("app_update.why.record_signature_not_fetched", &[("error", &e)]))?;
    let sig: rs::ManifestSignature = serde_json::from_slice(&sig_bytes).map_err(|e| humanity_core::i18n::tf("app_update.why.signature_malformed", &[("error", &e)]))?;
    rs::verify_manifest_bytes_with(&manifest, &sig, keys).map_err(|e| humanity_core::i18n::tf("app_update.why.record_invalid", &[("error", &e)]))?;
    let listed: rs::ReleaseManifest = serde_json::from_slice(&manifest).map_err(|e| humanity_core::i18n::tf("app_update.why.manifest_malformed", &[("error", &e)]))?;
    if listed.version.trim_start_matches('v') != job.tag.trim_start_matches('v') {
        return Err(humanity_core::i18n::tf("app_update.why.record_other", &[("listed", &listed.version), ("version", &job.tag)]));
    }
    let mut shown = -1i32;
    let mut progress = |p: f32| {
        let pct = (p.clamp(0.0, 1.0) * 100.0) as i32;
        if pct != shown {
            shown = pct;
            reply.send(UpdateMsg::LeftOutProgress(p));
        }
        true
    };
    match desktop::sync(job, &listed, &mut progress) {
        desktop::Synced::Staged { .. } => Ok(()),
        desktop::Synced::Skipped { why, .. } => Err(why),
    }
}

/// How often a desktop's download by itself asks, at the most, whether the charger is still in
/// ([`download_and_apply`], "Only while charging").
#[cfg(feature = "native")]
const CHARGER_EVERY: std::time::Duration = std::time::Duration::from_secs(1);

/// What [`download_and_apply`] answers when the release was found held back (the thread then
/// withdraws the download rather than calling it failed).
#[cfg(feature = "native")]
const HELD_BACK: &str = "held back by the HumanityOS project";

/// The start of a desktop's part-file name for a version's download: `HumanityOS.exe.update-`, then
/// the version and `.part` ([`download_and_apply`], [`Updater::cleanup_old_versions`]).
#[cfg(feature = "native")]
fn desktop_part_prefix(place: &Place) -> String {
    let name = place.exe.file_name().filter(|_| place.parts().is_none()).map(|n| n.to_string_lossy().to_string());
    format!("{}.update-", name.unwrap_or_else(|| "HumanityOS".into()))
}

/// Replace the running executable with the downloaded update. `in_place`: an update put in place earlier
/// in this run waits at `exe_path`, never started, and the program running is the `.old` file already.
/// Then only the one waiting is replaced: Windows lets nobody overwrite a program that runs, so the
/// second update of a run always failed there, and elsewhere it threw away the version to go back to
/// (BUG-714).
#[cfg(all(feature = "native", target_os = "windows"))]
fn apply_update(exe_path: &std::path::Path, update_path: &std::path::Path, in_place: bool) -> Result<(), String> {
    // On Windows, a running exe can be renamed but not deleted.
    // 1. Write restart_target.txt BEFORE any renames (so we know the target path)
    // 2. Rename current exe to .exe.old
    // 3. Rename the download to the original exe name
    // 4. Verify the new binary exists and is large enough
    // The .old file will be cleaned up on next launch.
    let old_path = exe_path.with_extension("exe.old");

    humanity_core::debug::push_debug(format!("Updater: exe_path = {}", exe_path.display()));
    humanity_core::debug::push_debug(format!("Updater: update_path = {}", update_path.display()));
    humanity_core::debug::push_debug(format!("Updater: old_path = {}", old_path.display()));

    let update_size = std::fs::metadata(update_path).map(|m| m.len()).unwrap_or(0);
    humanity_core::debug::push_debug(format!("Updater: update file size = {} bytes", update_size));
    log::info!("Updater: exe_path = {}", exe_path.display());
    log::info!("Updater: update_path = {}", update_path.display());
    log::info!("Updater: old_path = {}", old_path.display());
    log::info!("Updater: update file size = {} bytes", update_size);

    // Write restart_target.txt BEFORE any renames so we always know where the
    // new binary should end up, regardless of what current_exe() returns later.
    let parent = exe_path.parent().unwrap_or(std::path::Path::new("."));
    let restart_target_path = parent.join("restart_target.txt");
    if let Err(e) = std::fs::write(&restart_target_path, exe_path.to_string_lossy().as_bytes()) {
        humanity_core::debug::push_debug(format!("Updater: WARNING could not write restart_target.txt: {}", e));
        log::warn!("Updater: could not write restart_target.txt: {}", e);
    } else {
        humanity_core::debug::push_debug(format!("Updater: wrote restart_target.txt -> {}", exe_path.display()));
    }

    let running_kept = in_place && old_path.exists();
    if running_kept {
        log::info!("Updater: the running exe is .old already; the update waiting in its place is replaced");
    } else {
        // Remove any existing .old file first
        if old_path.exists() {
            humanity_core::debug::push_debug("Updater: removing existing .old file");
            log::info!("Updater: removing existing .old file");
            let _ = std::fs::remove_file(&old_path);
        }

        humanity_core::debug::push_debug("Updater: renaming running exe to .old");
        log::info!("Updater: renaming running exe to .old");
        std::fs::rename(exe_path, &old_path)
            .map_err(|e| {
                let msg = humanity_core::i18n::tf("app_update.why.not_renamed", &[("error", &e)]);
                humanity_core::debug::push_debug(format!("Updater: {}", msg));
                msg
            })?;
    }

    humanity_core::debug::push_debug("Updater: renaming the download to exe path");
    log::info!("Updater: renaming the download to exe path");
    if let Err(e) = std::fs::rename(update_path, exe_path) {
        let msg = humanity_core::i18n::tf("app_update.why.not_installed", &[("error", &e)]);
        if running_kept {
            log::error!("Updater: swap failed, the update that waited still does: {}", e);
            return Err(msg);
        }
        // Try to restore the original if the swap failed
        humanity_core::debug::push_debug(format!("Updater: swap failed, restoring original: {}", e));
        log::error!("Updater: swap failed, restoring original: {}", e);
        let _ = std::fs::rename(&old_path, exe_path);
        // Clean up restart_target.txt on failure
        let _ = std::fs::remove_file(&restart_target_path);
        return Err(msg);
    }

    // Post-swap verification: confirm the new binary exists at exe_path
    // and has a reasonable file size (> 1 MB)
    let new_size = std::fs::metadata(exe_path).map(|m| m.len()).unwrap_or(0);
    humanity_core::debug::push_debug(format!(
        "Updater: post-swap verification, new binary size = {} bytes",
        new_size
    ));

    if new_size < MIN_BINARY_SIZE {
        // Roll back: restore the old binary
        humanity_core::debug::push_debug(format!(
            "Updater: ROLLBACK. New binary too small ({} bytes). Restoring old binary.",
            new_size
        ));
        log::error!("Updater: new binary too small ({} bytes), rolling back", new_size);
        let _ = std::fs::remove_file(exe_path);
        let _ = std::fs::rename(&old_path, exe_path);
        let _ = std::fs::remove_file(&restart_target_path);
        return Err(humanity_core::i18n::tf("app_update.why.small_rolled_back", &[("bytes", &new_size), ("least", &MIN_BINARY_SIZE)]));
    }

    humanity_core::debug::push_debug(format!(
        "Updater: SUCCESS. New binary at {} ({} bytes), old at {}",
        exe_path.display(),
        new_size,
        old_path.display()
    ));
    log::info!(
        "Updater: SUCCESS. New binary at {} ({} bytes), old at {}",
        exe_path.display(),
        new_size,
        old_path.display()
    );
    Ok(())
}

/// Create a batch script that waits for this process to exit, then launches
/// the new exe. The script deletes itself after running. `behind`: this
/// instance was launched behind the window in front (`Updater::relaunch_behind`).
#[cfg(all(feature = "native", target_os = "windows"))]
pub fn create_restart_script(exe_path: &std::path::Path, behind: bool, quiet: bool) -> Result<PathBuf, String> {
    let bat_path = exe_path.with_extension("restart.bat");
    let exe_str = exe_path.to_string_lossy();
    // The relaunched exe's parent is cmd.exe, which the focus policy
    // (engine/launch_focus.rs) reads as a script launch -> background. So
    // the restart script must carry this instance's OWN focus state
    // forward (restart_focus).
    let focus_line = restart_focus(behind, quiet).map(|name| format!("set {name}=1\r\n")).unwrap_or_default();
    let script = format!(
        "@echo off\r\ntimeout /t 2 /nobreak >nul\r\n{}start \"\" \"{}\"\r\ndel \"%~f0\"\r\n",
        focus_line, exe_str
    );
    std::fs::write(&bat_path, script)
        .map_err(|e| format!("Failed to write restart script: {}", e))?;
    humanity_core::debug::push_debug(format!("Updater: created restart script at {}", bat_path.display()));
    Ok(bat_path)
}

/// The variable a restart sets to 1 for the new program, carrying this instance's focus
/// state forward (its parent will be cmd.exe, or this program, gone by then, which engine/launch_focus.rs reads as a script
/// launch): a foreground app comes back foreground; a quiet developer boot (a rig, `just
/// launch-bg`) comes back quiet and hidden; and a background launch nobody asked to be quiet (a
/// terminal, a .bat, Steam) sets nothing, so it comes back behind the other windows and VISIBLE, as
/// it started (the batch critic, 2026-11-14: NO_FOCUS also hides the window since 8278f84f7).
#[cfg(all(feature = "native", target_os = "windows"))]
pub fn restart_focus(behind: bool, quiet: bool) -> Option<&'static str> {
    match (behind, quiet) {
        (false, _) => Some("HUMANITY_TAKE_FOCUS"),
        (true, true) => Some("HUMANITY_NO_FOCUS"),
        (true, false) => None,
    }
}

/// Read the restart target path from restart_target.txt (written before the
/// binary swap). Falls back to the provided exe_path if the file is missing.
#[cfg(feature = "native")]
pub fn read_restart_target(exe_path: &std::path::Path) -> PathBuf {
    let parent = exe_path.parent().unwrap_or(std::path::Path::new("."));
    let target_file = parent.join("restart_target.txt");
    if let Ok(contents) = std::fs::read_to_string(&target_file) {
        let target = contents.trim().to_string();
        if !target.is_empty() {
            humanity_core::debug::push_debug(format!("Updater: restart target from file: {}", target));
            return PathBuf::from(target);
        }
    }
    humanity_core::debug::push_debug(format!(
        "Updater: no restart_target.txt found, using exe_path: {}",
        exe_path.display()
    ));
    exe_path.to_path_buf()
}

/// Replace the running executable with the downloaded update (Unix).
#[cfg(all(feature = "native", not(target_os = "windows")))]
fn apply_update(exe_path: &std::path::Path, update_path: &std::path::Path, in_place: bool) -> Result<(), String> {
    humanity_core::debug::push_debug(format!("Updater: applying update (Unix) to {}", exe_path.display()));

    // On Unix, we can replace the exe directly.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(update_path, std::fs::Permissions::from_mode(0o755));
    }

    // The exe it replaces is kept (desktop.rs `old_exe`) until the next swap replaces it, so a hold that
    // comes after the swap can put it back (2026-11-29). `in_place`: as on Windows above.
    let old_path = desktop::old_exe(exe_path);
    let running_kept = in_place && old_path.exists();
    if !running_kept {
        let _ = std::fs::remove_file(&old_path);
        if let Err(e) = std::fs::rename(exe_path, &old_path) {
            log::warn!("Updater: the running exe could not be kept as {} ({e}); a hold that comes after this swap cannot undo it", old_path.display());
        }
    }
    std::fs::rename(update_path, exe_path)
        .map_err(|e| {
            humanity_core::debug::push_debug(format!("Updater: Unix rename failed: {}", e));
            if !running_kept {
                let _ = std::fs::rename(&old_path, exe_path);
            }
            humanity_core::i18n::tf("app_update.why.not_replaced", &[("error", &e)])
        })?;

    // Post-swap verification
    let new_size = std::fs::metadata(exe_path).map(|m| m.len()).unwrap_or(0);
    humanity_core::debug::push_debug(format!(
        "Updater: post-swap verification, new binary size = {} bytes",
        new_size
    ));

    if new_size < MIN_BINARY_SIZE {
        let msg = humanity_core::i18n::tf("app_update.why.small", &[("bytes", &new_size), ("least", &MIN_BINARY_SIZE)]);
        humanity_core::debug::push_debug(format!("Updater: {}", msg));
        return Err(msg);
    }

    humanity_core::debug::push_debug(format!(
        "Updater: SUCCESS. Update applied to {} ({} bytes)",
        exe_path.display(),
        new_size
    ));
    log::info!("Update applied to {} ({} bytes)", exe_path.display(), new_size);
    Ok(())
}

/// Compare two semver strings. Returns true if `latest` is newer than `current`.
#[cfg(feature = "native")]
fn is_newer(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u32> {
        s.split('.')
            .filter_map(|p| p.parse::<u32>().ok())
            .collect()
    };
    let l = parse(latest);
    let c = parse(current);
    for i in 0..l.len().max(c.len()) {
        let lv = l.get(i).copied().unwrap_or(0);
        let cv = c.get(i).copied().unwrap_or(0);
        if lv > cv {
            return true;
        }
        if lv < cv {
            return false;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, signed: bool) -> ReleaseInfo {
        let asset = |name: &str| ReleaseAsset { name: name.to_string(), browser_download_url: format!("https://example.invalid/{tag}/{name}"), size: 1 };
        let mut assets = vec![
            asset("HumanityOS-windows-x64.exe"),
            asset("HumanityOS-linux-x64"),
            asset("HumanityOS-macos-arm64"),
            asset("HumanityOS-macos-x64"),
        ];
        if signed {
            assets.push(asset(MANIFEST_NAME));
            assets.push(asset("release-manifest.json.sig.json"));
        }
        ReleaseInfo { tag_name: tag.to_string(), name: tag.to_string(), body: String::new(), published_at: String::new(), assets, prerelease: false, draft: false }
    }

    /// AN UNSIGNED RELEASE IS NEVER OFFERED (the 2026-06-12 audit's rule, checked again after the
    /// verification moved to humanity_protocol::release_signature on 2026-11-02): with the release
    /// keys compiled in, a newer release without the signed manifest is passed over for the newest
    /// one that has it, and with no signed release newer than this build nothing is offered.
    ///
    /// Seen red 2026-11-02 with `require_manifest` forced to false in evaluate_update: "the unsigned
    /// v0.1549.0 was offered: Available { version: \"v0.1549.0\", ... }".
    #[test]
    fn an_unsigned_release_is_never_offered() {
        assert!(humanity_protocol::release_signature::embedded_pubkeys().is_provisioned(), "the release keys are compiled in");
        let mut u = Updater::new("0.1546.0");
        u.channel = UpdateChannel::AlwaysLatest;
        u.available_releases = vec![release("v0.1549.0", false), release("v0.1548.0", false), release("v0.1547.0", true), release("v0.1543.0", true)];
        u.evaluate_update();
        match &u.state {
            UpdateState::Available { version, .. } => assert_eq!(version, "v0.1547.0", "the unsigned {version} was offered: {:?}", u.state),
            other => panic!("the signed v0.1547.0 was not offered: {other:?}"),
        }
        u.available_releases = vec![release("v0.1549.0", false), release("v0.1543.0", true)];
        u.evaluate_update();
        assert!(matches!(u.state, UpdateState::UpToDate), "only an unsigned release is newer, so nothing is offered: {:?}", u.state);
    }

    /// AN UPDATE NEVER HIDES A PERSON'S GAME (the batch critic, 2026-11-14): a game a person started
    /// from a terminal, a .bat or another launcher opens behind the other windows but visible; after
    /// an in-app update its restart script must not set HUMANITY_NO_FOCUS, which since 8278f84f7 also
    /// hides the window (engine::rig_window), with no taskbar button and no sound. Only a quiet
    /// developer boot comes back quiet; a foreground game comes back foreground.
    ///
    /// Seen red 2026-11-14 with the rule before the fix (every background launch got NO_FOCUS).
    #[cfg(all(feature = "native", target_os = "windows"))]
    #[test]
    fn an_update_never_hides_a_persons_game() {
        let l = restart_focus(true, false);
        assert_eq!(l, None, "a person's background launch comes back hidden: {l:?}");
        assert_eq!(restart_focus(true, true), Some("HUMANITY_NO_FOCUS"), "a quiet developer boot stays quiet");
        assert_eq!(restart_focus(false, false), Some("HUMANITY_TAKE_FOCUS"), "a foreground game comes back foreground");
        assert_eq!(restart_focus(false, true), Some("HUMANITY_TAKE_FOCUS"), "foreground wins over quiet, as launch_in_background reads it");
    }

    /// A feed with nothing in it, so a check a test starts never reaches the network.
    fn no_releases() -> Result<Vec<ReleaseInfo>, String> {
        Ok(Vec::new())
    }

    /// TURNING "LOOK FOR UPDATES" OFF STOPS EVERY CHECK the app makes by itself, on a desktop and
    /// the phone alike (one setting, 2026-11-27): the one at start and the hourly one. Check now
    /// still looks once when pressed. Turned on, both run.
    ///
    /// Seen red 2026-11-27 with check_at_start and poll not asking the setting: "Desktop: looking is
    /// off, yet the start checked: Checking".
    #[test]
    fn turning_looking_off_stops_every_check() {
        for target in [UpdateTarget::Desktop, UpdateTarget::Phone] {
            let made = |channel: UpdateChannel| {
                let mut u = Updater::new("0.1578.0");
                u.target = target;
                u.feed = no_releases;
                u.channel = channel;
                u
            };
            let mut off = made(UpdateChannel::Disabled);
            off.check_at_start();
            assert_eq!(off.state, UpdateState::Idle, "{target:?}: looking is off, yet the start checked: {:?}", off.state);
            // The hour is up (an interval of nothing, rather than a clock moved back, which a
            // freshly started machine cannot do).
            off.check_interval = Some(std::time::Duration::ZERO);
            off.poll();
            assert_eq!(off.state, UpdateState::Idle, "{target:?}: looking is off, yet the hourly check ran: {:?}", off.state);
            off.check_now();
            assert_eq!(off.state, UpdateState::Checking, "{target:?}: Check now looks once even while looking is off");

            let mut on = made(UpdateChannel::AlwaysLatest);
            on.check_at_start();
            assert_eq!(on.state, UpdateState::Checking, "{target:?}: looking is on, yet the start did not check");
            let mut on = made(UpdateChannel::AlwaysLatest);
            on.check_interval = Some(std::time::Duration::ZERO);
            on.poll();
            assert_eq!(on.state, UpdateState::Checking, "{target:?}: looking is on, yet the hourly check did not run");
        }
    }

    /// "Look for updates" turned off STAYS off across a restart (2026-11-27, config.json
    /// `update_channel`): before, it went back to looking at every start, so off never held on a
    /// phone, which Android starts again often. A config from before the setting looks.
    ///
    /// Seen red 2026-11-27 with apply_to_gui_state not reading it back: "looking turned off came
    /// back on after a restart".
    #[test]
    fn looking_off_is_kept_across_a_restart() {
        let mut state = crate::gui::GuiState::default();
        state.updates.updater.channel = UpdateChannel::Disabled;
        let json = serde_json::to_string(&crate::config::AppConfig::from_gui_state(&state)).expect("serialize the config");
        let reloaded: crate::config::AppConfig = serde_json::from_str(&json).expect("read it back");
        let mut fresh = crate::gui::GuiState::default();
        reloaded.apply_to_gui_state(&mut fresh);
        assert_eq!(fresh.updates.updater.channel, UpdateChannel::Disabled, "looking turned off came back on after a restart");
        let old: crate::config::AppConfig = serde_json::from_str("{}").expect("a config from before the setting parses");
        assert_eq!(old.update_channel, UpdateChannel::AlwaysLatest, "a config from before the setting does not look for updates");
    }

    /// "When a new version is found" is kept across a restart like "Look for updates" (config.json
    /// `update_install`, 2026-11-28): a person who switched to Ask me first keeps it. By itself is the
    /// default (the operator, 2026-11-28: "I feel like auto-update should be default on to protect
    /// users."), for a fresh install and for a config from before the setting alike.
    ///
    /// Seen red 2026-11-28 with apply_to_gui_state not reading it back, in its first form (Ask me
    /// first the default, Install by itself kept): "Install by itself came back as AskFirst after a
    /// restart". Turned round the same hour, when the operator made Install by itself the default.
    #[test]
    fn the_install_choice_is_kept_across_a_restart_and_defaults_to_by_itself() {
        assert_eq!(Updater::new("0.1578.0").install_mode, InstallMode::ByItself, "a fresh install must install by itself");
        let mut state = crate::gui::GuiState::default();
        state.updates.updater.install_mode = InstallMode::AskFirst;
        let json = serde_json::to_string(&crate::config::AppConfig::from_gui_state(&state)).expect("serialize the config");
        let reloaded: crate::config::AppConfig = serde_json::from_str(&json).expect("read it back");
        let mut fresh = crate::gui::GuiState::default();
        reloaded.apply_to_gui_state(&mut fresh);
        assert_eq!(fresh.updates.updater.install_mode, InstallMode::AskFirst, "Ask me first came back as {:?} after a restart", fresh.updates.updater.install_mode);
        let old: crate::config::AppConfig = serde_json::from_str("{}").expect("a config from before the setting parses");
        assert_eq!(old.update_install, InstallMode::ByItself, "a config from before the setting must install by itself, the default");
    }

    /// "Also download on mobile data" is kept across a restart (config.json `update_mobile_data`),
    /// and is off for a fresh install and for a config from before the setting: an update downloads
    /// by itself only on Wi-Fi unless the person chose otherwise (the operator, 2026-11-28: "for people
    /// with unlimited data they can have it auto-update on mobile data.").
    ///
    /// Seen red 2026-11-28 with apply_to_gui_state not reading it back: "Also download on mobile data
    /// came back off after a restart".
    #[test]
    fn the_mobile_data_choice_is_kept_and_off_by_default() {
        assert!(!Updater::new("0.1578.0").on_mobile_data, "a fresh install must not download on mobile data by itself");
        let mut state = crate::gui::GuiState::default();
        state.updates.updater.on_mobile_data = true;
        let json = serde_json::to_string(&crate::config::AppConfig::from_gui_state(&state)).expect("serialize the config");
        let reloaded: crate::config::AppConfig = serde_json::from_str(&json).expect("read it back");
        let mut fresh = crate::gui::GuiState::default();
        reloaded.apply_to_gui_state(&mut fresh);
        assert!(fresh.updates.updater.on_mobile_data, "Also download on mobile data came back off after a restart");
        let old: crate::config::AppConfig = serde_json::from_str("{}").expect("a config from before the setting parses");
        assert!(!old.update_mobile_data, "a config from before the setting must not download on mobile data by itself");
    }

    /// Every version a test streamed into "Android's session", with whether it was by itself and the
    /// SHA-256 it was told to take. The stream runs on a thread of its own, so this is shared; tests run
    /// side by side, so each uses versions of its own.
    static STAGED: std::sync::Mutex<Vec<(String, bool, String)>> = std::sync::Mutex::new(Vec::new());

    thread_local! {
        /// What the test thread (where the updater's poll runs) asked of "Android" besides streaming:
        /// "commit", "abandon", "tell <version>".
        static CALLS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    fn calls() -> Vec<String> {
        CALLS.with(|c| c.borrow().clone())
    }

    fn staging(version: &str, by_itself: bool, sha256: &str) -> Result<phone::Handoff, phone::Refusal> {
        STAGED.lock().unwrap().push((version.to_string(), by_itself, sha256.to_string()));
        Ok(phone::Handoff::Staged)
    }

    fn needs_the_person(version: &str, by_itself: bool, sha256: &str) -> Result<phone::Handoff, phone::Refusal> {
        STAGED.lock().unwrap().push((version.to_string(), by_itself, sha256.to_string()));
        Ok(if by_itself { phone::Handoff::NeedsPerson { key: "app_update.fallback_allow", detail: String::new() } } else { phone::Handoff::Staged })
    }

    fn committing() -> Result<(), phone::Refusal> {
        CALLS.with(|c| c.borrow_mut().push("commit".into()));
        Ok(())
    }

    fn abandoning() {
        CALLS.with(|c| c.borrow_mut().push("abandon".into()));
    }

    /// A release check's verdicts for a test (no network): signed, no manifest, not listed.
    fn vet_signed(_: &str, _: Option<&str>, _: Option<&str>) -> phone::Vetted {
        phone::Vetted::Signed(SIGNED.into())
    }

    fn vet_no_manifest(_: &str, _: Option<&str>, _: Option<&str>) -> phone::Vetted {
        phone::Vetted::NoManifest
    }

    fn vet_not_listed(_: &str, _: Option<&str>, _: Option<&str>) -> phone::Vetted {
        phone::Vetted::NotListed
    }

    /// Poll until a release check under way has answered (at most two seconds).
    fn until_checked(u: &mut Updater) {
        // 20 s, not 2: the loop ends the moment the work is done, so this only bounds a hang; 2 s
        // failed once under a busy test run (2026-12-09, logged FLAKY, passing alone in 0.3 s).
        let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
        u.poll();
        while matches!(u.release_check, ReleaseCheck::Running(_)) && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(5));
            u.poll();
        }
    }

    fn clearing() {
        CALLS.with(|c| c.borrow_mut().push("clear".into()));
    }

    fn telling(version: &str) {
        CALLS.with(|c| c.borrow_mut().push(format!("tell {version}")));
    }

    fn no_answer() -> Option<phone::Answer> {
        None
    }

    fn android_asks() -> Option<phone::Answer> {
        Some(phone::Answer::Confirm)
    }

    fn on_wifi() -> bool {
        false
    }

    fn on_mobile_data() -> bool {
        true
    }

    fn screen_is_on() -> bool {
        true
    }

    fn screen_is_off() -> bool {
        false
    }

    /// "Android" for a test: streams and commits nothing real, on Wi-Fi, the screen on.
    fn test_android() -> phone::Android {
        phone::Android {
            stage: staging,
            commit: committing,
            abandon: abandoning,
            answer: no_answer,
            metered: on_wifi,
            screen_on: screen_is_on,
            tell_updating: telling,
            clear: clearing,
            vet: vet_signed,
            plan: no_plan,
            waiting: nothing_waits,
            inspect: |_, _| Err(phone::Refusal::UpdateApkRefused("this test inspects no update APK".into())),
        }
    }

    /// No smaller update planned (a test that reaches a plan says so: the whole APK).
    fn no_plan(_: &data_sync::PlanJob) -> Result<Option<data_sync::Plan>, String> {
        Ok(None)
    }

    /// Nothing in the updates folder (there is none on this desktop).
    fn nothing_waits(_: &str) -> Option<phone::Waiting> {
        None
    }

    /// What `version` was streamed as: (by itself, the SHA-256 Android was told to take).
    fn staged(version: &str) -> Vec<(bool, String)> {
        STAGED.lock().unwrap().iter().filter(|(v, _, _)| v == version).map(|(_, b, s)| (*b, s.clone())).collect()
    }

    /// The SHA-256 a test's signed manifest names for the APK.
    const SIGNED: &str = "5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1";

    /// A phone updater with `version` downloaded and waiting, the release check made with `check`.
    fn waiting_on_phone(version: &str, mode: InstallMode, check: phone::Vetted) -> Updater {
        let mut u = Updater::new("0.1578.0");
        u.target = UpdateTarget::Phone;
        u.feed = no_releases;
        u.android = test_android();
        u.install_mode = mode;
        u.state = UpdateState::Ready { version: version.to_string() };
        u.release_check = ReleaseCheck::Done(version.to_string(), check);
        u
    }

    /// Poll until a stream under way has answered (at most two seconds).
    fn until_handed(u: &mut Updater) {
        // 20 s, not 2: the loop ends the moment the work is done, so this only bounds a hang; 2 s
        // failed once under a busy test run (2026-12-09, logged FLAKY, passing alone in 0.3 s).
        let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
        u.poll();
        while u.handing && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(5));
            u.poll();
        }
    }

    /// AN UPDATE INSTALLS BY ITSELF ONLY WHEN "INSTALL BY ITSELF" IS CHOSEN AND THE PERSON LEFT THE
    /// APP WITHOUT WORDS BEHIND (2026-11-28): Android ends the app to replace it, so an install while
    /// it is in use would close it under them, and one while they had a text box with the keyboard, or
    /// words typed and not sent, would lose those words. "Ask me first" never installs by itself. The
    /// install by itself hands Android the SHA-256 the signed release manifest names, so Android takes
    /// only those bytes (the batch critic's finding 3).
    ///
    /// Seen red 2026-11-28 with install_if_away not asking whether the person left words behind: "an
    /// update installed by itself while the person had left words behind: [(true, ...)]".
    #[test]
    fn an_update_installs_by_itself_only_when_the_person_left_without_words_behind() {
        let v = "v0.1590.0";
        let mut u = waiting_on_phone(v, InstallMode::AskFirst, phone::Vetted::Signed(SIGNED.into()));
        u.android.screen_on = screen_is_off;
        u.left_app(false);
        until_handed(&mut u);
        assert!(staged(v).is_empty(), "Ask me first installed by itself: {:?}", staged(v));

        let v = "v0.1590.1";
        let mut u = waiting_on_phone(v, InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.android.screen_on = screen_is_off;
        u.install_if_away();
        until_handed(&mut u);
        assert!(staged(v).is_empty(), "an update installed by itself while the app was in use: {:?}", staged(v));
        u.left_app(true);
        until_handed(&mut u);
        assert!(staged(v).is_empty(), "an update installed by itself while the person had left words behind: {:?}", staged(v));
        u.came_back();
        u.left_app(false);
        until_handed(&mut u);
        assert_eq!(staged(v), vec![(true, SIGNED.to_string())], "the person left without words behind: by itself, with the signed hash");
        assert_eq!(calls(), vec!["commit".to_string()], "the stream was not handed over");
        assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.installing_by_itself"), "the line does not say it is installing by itself");
    }

    /// IT WAITS A MINUTE AFTER THE PERSON LEFT, UNLESS THE SCREEN IS OFF (2026-11-28, the batch
    /// critic's finding 1): someone who pressed Home to copy a code and came straight back must not
    /// find the app closed by Android replacing it. With the screen off nobody is looking.
    ///
    /// Seen red 2026-11-28 with install_if_away not waiting: "it installed the moment the person left,
    /// the screen on".
    #[test]
    fn it_waits_a_minute_after_the_person_left_unless_the_screen_is_off() {
        let v = "v0.1590.2";
        let mut u = waiting_on_phone(v, InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.left_app(false);
        until_handed(&mut u);
        assert!(staged(v).is_empty(), "it installed the moment the person left, the screen on");
        u.away = Some(Away { since: std::time::Instant::now() - AWAY_BEFORE_INSTALL - std::time::Duration::from_secs(1), busy: false });
        u.install_if_away();
        until_handed(&mut u);
        assert_eq!(staged(v).len(), 1, "a minute after the person left, it did not install");

        let v = "v0.1590.3";
        let mut u = waiting_on_phone(v, InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.android.screen_on = screen_is_off;
        u.left_app(false);
        until_handed(&mut u);
        assert_eq!(staged(v).len(), 1, "with the screen off it need not wait");
    }

    /// THE APP IS KEPT WHEN THE PERSON COMES BACK WHILE THE UPDATE STREAMS (2026-11-28, the batch
    /// critic's finding 1): streaming the APK into Android's session and handing it over are two
    /// steps, and the second asks again whether the person is still away; came back, the session is
    /// dropped and Android never gets it.
    ///
    /// Seen red 2026-11-28 with handed committing whatever the person did: "the person came back while
    /// it streamed, yet it was handed over: [\"commit\"]".
    #[test]
    fn the_app_is_kept_when_the_person_comes_back_while_it_streams() {
        let v = "v0.1590.4";
        let mut u = waiting_on_phone(v, InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.android.screen_on = screen_is_off;
        u.left_app(false);
        u.came_back();
        until_handed(&mut u);
        assert_eq!(staged(v).len(), 1, "it did not stream");
        assert_eq!(calls(), vec!["abandon".to_string()], "the person came back while it streamed, yet it was handed over: {:?}", calls());
    }

    /// THE PERSON IS TOLD THAT STAYING CONNECTED STOPS (2026-11-28, the batch critic's finding 4):
    /// Android ends the app, and its stay-connected service with it, to replace it, so with Stay
    /// connected on a notice says so just before an install by itself is handed over. Off, nothing.
    ///
    /// Seen red 2026-11-28 with handed not telling: "Stay connected is on, yet no notice: [\"commit\"]".
    #[test]
    fn the_person_is_told_staying_connected_stops() {
        let v = "v0.1590.5";
        let mut u = waiting_on_phone(v, InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.android.screen_on = screen_is_off;
        u.stay_connected = true;
        u.left_app(false);
        until_handed(&mut u);
        assert_eq!(calls(), vec![format!("tell {v}"), "commit".to_string()], "Stay connected is on, yet no notice: {:?}", calls());
    }

    /// NOT NOW MEANS NOT NOW (2026-11-28, the batch critic's finding 5): an offered or waiting version
    /// the person said Not now to neither downloads nor installs by itself for the rest of the run.
    ///
    /// Seen red 2026-11-28 with Not now only hiding the line: "Not now, yet it installed by itself".
    #[test]
    fn not_now_keeps_an_update_from_installing_by_itself_this_run() {
        let v = "v0.1590.6";
        let mut u = waiting_on_phone(v, InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.android.screen_on = screen_is_off;
        u.hide_offer();
        u.left_app(false);
        until_handed(&mut u);
        assert!(staged(v).is_empty(), "Not now, yet it installed by itself");

        let mut u = offered_on_phone("v0.1593.9", InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.hide_offer();
        u.poll();
        assert!(matches!(u.state, UpdateState::Available { .. }), "Not now, yet it downloaded by itself: {:?}", u.state);
    }

    /// A RELEASE WITHOUT A SIGNED LISTING ASKS, AND THE LINE SAYS WHICH (2026-11-28): with no person
    /// looking at the update before it runs, only a release whose manifest, signed with the release
    /// keys, lists the APK installs without asking. One whose signed manifest does not list the APK
    /// (or that has no manifest) falls back to asking for that release, the line says which under it,
    /// and Install asks Android with no hash to hold it to (a manifest that does not check out is
    /// refused instead: the test below).
    ///
    /// Seen red 2026-11-28 with settle_by_itself not saying the fallback: "the line does not say why
    /// v0.1591.0 asks: None".
    #[test]
    fn a_release_that_fails_the_release_check_asks_and_says_why() {
        let v = "v0.1591.0";
        let why = "this release's signed manifest does not list HumanityOS-android-arm64.apk";
        let mut u = waiting_on_phone(v, InstallMode::ByItself, phone::Vetted::NotListed);
        u.android.screen_on = screen_is_off;
        u.poll();
        assert_eq!(u.note_shown(), Some(("app_update.fallback_unverified", why)), "the line does not say why {v} asks: {:?}", u.note_shown());
        let words = crate::gui::bottom_strip::update_offer::sentence(&u);
        assert!(words.contains(v) && !words.contains("app_update."), "the line's words: {words}");
        u.left_app(false);
        until_handed(&mut u);
        assert!(staged(v).is_empty(), "a release that did not pass the release check installed by itself: {:?}", staged(v));
        u.came_back();
        // Install reads the manifest again first (the batch critic's third look); it still does not list it.
        u.available_releases = vec![phone_release(v)];
        u.android.vet = vet_not_listed;
        u.install_downloaded();
        until_checked(&mut u);
        until_handed(&mut u);
        assert_eq!(staged(v), vec![(false, String::new())], "Install must ask Android, with no signed hash, for a release that did not pass the check");
        assert_eq!(calls(), vec!["commit".to_string()], "an install the person asked for is handed over at once");
    }

    /// WHEN ANDROID WANTS THE PERSON ANYWAY, THE APP ASKS THEM (2026-11-28; the reference: "Session
    /// owners should always be prepared to handle PackageInstaller.STATUS_PENDING_USER_ACTION"):
    /// Android's "confirm" answer, or "Install unknown apps" off, turns that release to asking, says it
    /// as Android's rule on the line, and never tries by itself again for it; Install then asks.
    ///
    /// Seen red 2026-11-28 with Android's "confirm" answer not turning the release to asking: "after
    /// Android asked for the person, v0.1592.0 installed by itself again: [true, true]".
    #[test]
    fn when_android_wants_the_person_the_app_asks_them() {
        let v = "v0.1592.0";
        let mut u = waiting_on_phone(v, InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.android.screen_on = screen_is_off;
        u.android.answer = android_asks;
        u.left_app(false);
        until_handed(&mut u);
        assert_eq!(staged(v).len(), 1);
        assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.fallback_confirm"), "the line does not say Android asked: {:?}", u.note_shown());
        u.came_back();
        u.left_app(false);
        until_handed(&mut u);
        let by_itself: Vec<bool> = staged(v).iter().map(|(b, _)| *b).collect();
        assert_eq!(by_itself, vec![true], "after Android asked for the person, {v} installed by itself again: {by_itself:?}");
        u.came_back();
        u.install_downloaded();
        until_handed(&mut u);
        let by_itself: Vec<bool> = staged(v).iter().map(|(b, _)| *b).collect();
        assert_eq!(by_itself, vec![true, false], "Install must ask after Android asked for the person");

        let v = "v0.1592.1";
        let mut u = waiting_on_phone(v, InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.android.screen_on = screen_is_off;
        u.android.stage = needs_the_person;
        u.left_app(false);
        until_handed(&mut u);
        assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.fallback_allow"), "the line does not say Install unknown apps is needed");
        assert!(!u.installs_without_asking(v), "with Install unknown apps off, {v} still tries by itself");
    }

    /// A phone release carrying the APK (about 170 MB, as the real ones do) and its checksum.
    fn phone_release(tag: &str) -> ReleaseInfo {
        let asset = |name: &str, size: u64| ReleaseAsset { name: name.to_string(), browser_download_url: format!("https://example.invalid/{tag}/{name}"), size };
        ReleaseInfo {
            tag_name: tag.to_string(),
            name: tag.to_string(),
            body: String::new(),
            published_at: String::new(),
            assets: vec![asset(phone::APK_NAME, 169_035_979), asset(phone::APK_SUM_NAME, 95)],
            prerelease: false,
            draft: false,
        }
    }

    /// A phone updater with `version` offered, the release check made with `check`.
    fn offered_on_phone(version: &str, mode: InstallMode, check: phone::Vetted) -> Updater {
        let mut u = Updater::new("0.1578.0");
        u.target = UpdateTarget::Phone;
        u.feed = no_releases;
        u.android = test_android();
        u.install_mode = mode;
        u.available_releases = vec![phone_release(version)];
        u.evaluate_update();
        assert!(matches!(u.state, UpdateState::Available { .. }), "the release was not offered: {:?}", u.state);
        u.release_check = ReleaseCheck::Done(version.to_string(), check);
        u
    }

    /// "INSTALL BY ITSELF" DOWNLOADS ON ITS OWN ONLY ON WI-FI, AND ONLY A RELEASE THAT PASSED THE
    /// CHECK (2026-11-28, the batch critic's finding 2, and the operator: "Default to install by
    /// itself, with the option to auto download on wifi, and for people with unlimited data they can
    /// have it auto-update on mobile data."): each update is the whole app again, about 170 MB. On
    /// mobile data the line offers it with its size and Download, saying why; with "Also download on
    /// mobile data" it downloads there too; a release whose signed manifest does not list the APK is
    /// not downloaded on its own (it could not install by itself anyway). "Ask me first" offers it and
    /// waits. (On this desktop the phone's updates folder does not exist, so a download started stops
    /// at once and says so: that it stopped shows it started.)
    ///
    /// Seen red 2026-11-28 with settle_by_itself not asking about the network: "on mobile data, by
    /// itself, it downloaded 161.2 MB on its own: Failed { ... }".
    #[test]
    fn install_by_itself_downloads_on_its_own_only_on_wifi_and_only_a_checked_release() {
        let started = |u: &Updater| matches!(u.state, UpdateState::Failed { key: "app_update.phone_only", .. });

        let mut u = offered_on_phone("v0.1593.0", InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.android.metered = on_mobile_data;
        u.poll();
        assert!(!started(&u), "on mobile data, by itself, it downloaded 161.2 MB on its own: {:?}", u.state);
        assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.offer_metered"), "the line does not say it waits for Wi-Fi");
        let words = crate::gui::bottom_strip::update_offer::sentence(&u);
        assert!(words.contains("161.2 MB") && words.contains("mobile data"), "the offer on mobile data must name its size and why it waits: {words}");

        let mut u = offered_on_phone("v0.1593.1", InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.android.metered = on_mobile_data;
        u.on_mobile_data = true;
        u.poll();
        assert!(started(&u), "Also download on mobile data is on, yet it did not download: {:?}", u.state);

        let mut u = offered_on_phone("v0.1593.2", InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.poll();
        assert!(started(&u), "on Wi-Fi, by itself, it did not download: {:?}", u.state);

        let mut u = offered_on_phone("v0.1593.3", InstallMode::ByItself, phone::Vetted::NoManifest);
        u.poll();
        assert!(!started(&u), "a release that did not pass the check downloaded on its own: {:?}", u.state);
        assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.offer_unverified"));

        let mut u = offered_on_phone("v0.1593.4", InstallMode::AskFirst, phone::Vetted::Signed(SIGNED.into()));
        u.poll();
        assert!(matches!(u.state, UpdateState::Available { .. }) && u.note_shown().is_none(), "Ask me first did not just offer it: {:?}", u.state);
    }

    /// A CHECK OR A SECOND DOWNLOAD NEVER STARTS DURING A DOWNLOAD (2026-11-28, the batch critic's
    /// finding 6): Check now is always drawn, and a check during a download could start a second
    /// download into the same `.part` file. The downloading line names the size.
    ///
    /// Seen red 2026-11-28 with check_now refusing only during a check: "Check now during a download
    /// started a check: Checking".
    #[test]
    fn a_check_or_a_second_download_never_starts_during_a_download() {
        let mut u = Updater::new("0.1578.0");
        u.target = UpdateTarget::Phone;
        u.feed = no_releases;
        u.available_releases = vec![phone_release("v0.1594.0")];
        u.download_size = 169_035_979;
        let downloading = UpdateState::Downloading { version: "v0.1594.0".into(), progress: 0.3 };
        u.state = downloading.clone();
        u.check_now();
        assert_eq!(u.state, downloading, "Check now during a download started a check: {:?}", u.state);
        u.download_version("v0.1594.0");
        assert_eq!(u.state, downloading, "a second download started during one: {:?}", u.state);
        let words = crate::gui::bottom_strip::update_offer::sentence(&u);
        assert!(words.contains("161.2 MB"), "the downloading line does not name its size: {words}");
    }

    /// THE DESKTOP TAKES ITS OWN BINARY, NEVER THE RELAY'S (2026-11-28, the batch critic): the
    /// release's assets are matched by their exact published names (build-desktop.yml `asset_name`),
    /// so `HumanityOS-relay-linux-x64`, listed first, is never taken for the Linux desktop app.
    ///
    /// Seen red 2026-11-28 with the old match on "contains linux-x64": "the Linux desktop would have
    /// downloaded HumanityOS-relay-linux-x64".
    #[test]
    fn the_desktop_takes_its_own_binary_never_the_relays() {
        let asset = |name: &str| ReleaseAsset { name: name.to_string(), browser_download_url: format!("https://example.invalid/{name}"), size: 1 };
        let assets = vec![
            asset("HumanityOS-relay-linux-arm64"),
            asset("HumanityOS-relay-linux-x64"),
            asset("HumanityOS-linux-x64.tar.gz"),
            asset("HumanityOS-linux-x64"),
            asset("HumanityOS-windows-x64.exe"),
        ];
        let linux = find_desktop_asset(&assets, "HumanityOS-linux-x64").map(|a| a.name.as_str());
        assert_eq!(linux, Some("HumanityOS-linux-x64"), "the Linux desktop would have downloaded {}", linux.unwrap_or("nothing"));
        let not_desktop: Vec<ReleaseAsset> = assets.iter().take(3).cloned().collect();
        assert_eq!(find_desktop_asset(&not_desktop, "HumanityOS-linux-x64").map(|a| a.name.as_str()), None, "a relay or an archive is not the desktop binary");
        assert_eq!(find_desktop_asset(&assets, "HumanityOS-windows-x64.exe").map(|a| a.name.as_str()), Some("HumanityOS-windows-x64.exe"));
        assert_eq!(find_platform_asset(&assets).map(|a| a.name.as_str()), desktop_asset_name().filter(|n| assets.iter().any(|a| a.name == *n)));
    }

    fn refusing(version: &str, by_itself: bool, sha256: &str) -> Result<phone::Handoff, phone::Refusal> {
        STAGED.lock().unwrap().push((version.to_string(), by_itself, sha256.to_string()));
        Err(phone::Refusal::NotSigned(format!("the downloaded file's SHA-256 is {}, not the one the release's signed manifest names", "ab".repeat(32))))
    }

    /// A FILE THE SIGNED MANIFEST CONTRADICTS IS REFUSED, IN EITHER MODE (2026-11-28, the batch
    /// critic's second review): whenever a valid signed manifest lists the APK, Android is handed its
    /// hash whether it asks the person or not, and bytes with another hash are a refusal: the line says
    /// it is not the release that was signed, and there is no Install (before, the mismatch fell back to
    /// asking, and Android's one generic "update this app?" would install a file swapped after the
    /// manifest was made; "Ask me first" never read the manifest at all).
    ///
    /// Seen red 2026-11-28 with hand_over handing no hash when asking: "asking, Android must be handed
    /// the signed hash: [(false, \"\")]".
    #[test]
    fn a_file_the_signed_manifest_contradicts_is_refused_in_either_mode() {
        let v = "v0.1595.0";
        let mut u = waiting_on_phone(v, InstallMode::AskFirst, phone::Vetted::Signed(SIGNED.into()));
        u.android.stage = refusing;
        u.install_downloaded();
        until_handed(&mut u);
        assert_eq!(staged(v), vec![(false, SIGNED.to_string())], "asking, Android must be handed the signed hash: {:?}", staged(v));
        assert!(
            matches!(&u.state, UpdateState::Failed { key: "app_update.not_signed_release", .. }),
            "a file the signed manifest contradicts must be refused, not offered: {:?}",
            u.state
        );
        assert!(calls().is_empty(), "nothing may be handed over: {:?}", calls());

        let v = "v0.1595.1";
        let mut u = waiting_on_phone(v, InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.android.stage = refusing;
        u.android.screen_on = screen_is_off;
        u.left_app(false);
        until_handed(&mut u);
        assert!(matches!(&u.state, UpdateState::Failed { key: "app_update.not_signed_release", .. }), "by itself, a contradicted file must be refused too: {:?}", u.state);
    }

    /// "ASK ME FIRST" READS THE SIGNED MANIFEST BEFORE INSTALLING (2026-11-28): Install waits for the
    /// release check and goes on once it answers, handing Android the signed hash; only a release with
    /// no signed manifest, or one that does not list the APK, is installed by asking without a hash,
    /// and the line says which.
    ///
    /// Seen red 2026-11-28 with Install handing over before the check: "Install handed the update over
    /// before the release's signed manifest was read: [(false, \"\")]".
    #[test]
    fn ask_me_first_reads_the_signed_manifest_before_installing() {
        let v = "v0.1595.2";
        let mut u = waiting_on_phone(v, InstallMode::AskFirst, phone::Vetted::NoManifest);
        u.release_check = ReleaseCheck::Running(v.to_string());
        u.install_downloaded();
        until_handed(&mut u);
        assert!(staged(v).is_empty(), "Install handed the update over before the release's signed manifest was read: {:?}", staged(v));
        assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.checking_release"));
        u.tx.send(UpdateMsg::Checked(v.to_string(), phone::Vetted::Signed(SIGNED.into()))).unwrap();
        until_handed(&mut u);
        assert_eq!(staged(v), vec![(false, SIGNED.to_string())], "once checked, Install must go on with the signed hash");

        let v = "v0.1595.3";
        let mut u = waiting_on_phone(v, InstallMode::AskFirst, phone::Vetted::NoManifest);
        u.poll();
        let note = u.note_shown();
        assert!(note.is_some_and(|(_, d)| d.contains("no signed release manifest")), "the line must say there is no signed manifest: {note:?}");
        u.available_releases = vec![phone_release(v)];
        u.android.vet = vet_no_manifest;
        u.install_downloaded();
        until_checked(&mut u);
        until_handed(&mut u);
        assert_eq!(staged(v), vec![(false, String::new())], "with no signed manifest, Install asks Android with no hash");
    }

    /// A RELEASE WHOSE SIGNED MANIFEST DOES NOT CHECK OUT IS REFUSED (2026-11-28): a signature that
    /// does not verify (or another version, or not a manifest) is not a reason to ask instead; the file
    /// is deleted and the line says so.
    ///
    /// Seen red 2026-11-28 with a refused check treated as asking: "a release whose signed manifest
    /// does not check out was offered: Ready { ... }".
    #[test]
    fn a_release_whose_signed_manifest_does_not_check_out_is_refused() {
        let v = "v0.1595.4";
        let mut u = waiting_on_phone(v, InstallMode::AskFirst, phone::Vetted::Refused("ed25519 signature verification FAILED".into()));
        u.poll();
        assert!(
            matches!(&u.state, UpdateState::Failed { key: "app_update.release_record_invalid", detail, .. } if detail.contains("FAILED")),
            "a release whose signed manifest does not check out was offered: {:?}",
            u.state
        );
    }

    /// A SCREEN TURNED BACK ON DURING THE STREAM KEEPS THE APP (2026-11-28, the batch critic's second
    /// review): the screen-off answer is asked again just before the hand-off; the screen timed out,
    /// the stream started, the person woke the phone, so the session is dropped.
    ///
    /// Seen red 2026-11-28 with the hand-off trusting the answer from before the stream: "the screen
    /// came back on during the stream, yet it was handed over: [\"commit\"]".
    #[test]
    fn a_screen_turned_back_on_during_the_stream_keeps_the_app() {
        let v = "v0.1595.5";
        let mut u = waiting_on_phone(v, InstallMode::ByItself, phone::Vetted::Signed(SIGNED.into()));
        u.android.screen_on = screen_is_off;
        u.left_app(false);
        u.android.screen_on = screen_is_on;
        until_handed(&mut u);
        assert_eq!(staged(v).len(), 1, "it did not stream");
        assert_eq!(calls(), vec!["abandon".to_string()], "the screen came back on during the stream, yet it was handed over: {:?}", calls());
    }

    /// A DOWNLOAD BY ITSELF THAT MOVES ONTO MOBILE DATA WAITS FOR WI-FI (2026-11-28): stopped cleanly
    /// (phone::download_apk's `progress`), it is offered again with its size, saying it waits for
    /// Wi-Fi; it continues there from the part kept (fetch.rs).
    ///
    /// Seen red 2026-11-28 with the stop taken for a failed download: "a download stopped for mobile
    /// data was shown as failed: Failed { ... }".
    #[test]
    fn a_download_by_itself_that_moves_onto_mobile_data_waits_for_wifi() {
        let v = "v0.1595.6";
        let mut u = Updater::new("0.1578.0");
        u.target = UpdateTarget::Phone;
        u.feed = no_releases;
        u.android = test_android();
        u.available_releases = vec![phone_release(v)];
        u.state = UpdateState::Downloading { version: v.to_string(), progress: 0.4 };
        u.tx.send(UpdateMsg::Failed(phone::PAUSED_KEY, String::new())).unwrap();
        u.poll();
        assert!(matches!(&u.state, UpdateState::Available { version, .. } if version == v), "a download stopped for mobile data was shown as failed: {:?}", u.state);
        assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.offer_metered"), "the line does not say it waits for Wi-Fi");
    }

    /// A DOWNLOAD BY ITSELF WHOSE CONNECTION STAYS DOWN WAITS AND CONTINUES (2026-11-28, fetch.rs):
    /// nobody asked for it, so after fetch.rs rode out the short drops it goes back to the offer, saying
    /// it continues where it stopped, and tries again in a minute, not on the next poll; a download the
    /// person asked for stops with Try again (which continues from the part kept).
    ///
    /// Seen red 2026-11-28 before the by-itself case was told apart: "a download by itself whose
    /// connection dropped stopped with Try again: Failed { ... }".
    #[test]
    fn a_download_by_itself_whose_connection_stays_down_waits_and_continues() {
        let v = "v0.1595.7";
        let made = |by_itself: bool| {
            let mut u = Updater::new("0.1578.0");
            u.target = UpdateTarget::Phone;
            u.feed = no_releases;
            u.android = test_android();
            u.available_releases = vec![phone_release(v)];
            u.release_check = ReleaseCheck::Done(v.to_string(), phone::Vetted::Signed(SIGNED.into()));
            u.state = UpdateState::Downloading { version: v.to_string(), progress: 0.4 };
            u.downloading_by_itself = by_itself;
            u.tx.send(UpdateMsg::Failed("app_update.failed_download", "Read error: connection reset".into())).unwrap();
            u.poll();
            u
        };
        let u = made(true);
        assert!(matches!(&u.state, UpdateState::Available { version, .. } if version == v), "a download by itself whose connection dropped stopped with Try again: {:?}", u.state);
        assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.offer_interrupted"), "the line does not say it continues");
        assert!(u.next_network_check.is_some_and(|t| t > std::time::Instant::now() + std::time::Duration::from_secs(30)), "it would try again on the next poll, not in a minute");
        let asked = made(false);
        assert!(matches!(&asked.state, UpdateState::Failed { key: "app_update.failed_download", .. }), "a download the person asked for must stop with Try again: {:?}", asked.state);
    }

    /// LEFTOVER SESSIONS ARE DROPPED AT START (2026-11-28, the batch critic's second review): a failed
    /// hand-off, or the app ending between streaming and handing over, leaves a session that cannot
    /// install but holds a whole APK; the next start drops them.
    ///
    /// Seen red 2026-11-28 with the start not clearing: "the start did not drop leftover sessions: []".
    #[test]
    fn leftover_sessions_are_dropped_at_start() {
        let mut u = Updater::new("0.1578.0");
        u.target = UpdateTarget::Phone;
        u.android = test_android();
        u.take_updated_at_start();
        assert_eq!(calls(), vec!["clear".to_string()], "the start did not drop leftover sessions: {:?}", calls());
    }

    /// AN OFFLINE INSTALL WAITS A MINUTE BETWEEN TRIES (2026-11-28, the batch critic's third look): a
    /// manifest that cannot be fetched is tried again once a minute even while an Install waits for
    /// it, and the line says so; before, the waiting Install re-fetched on every poll, a tight loop that
    /// woke the frame and logged each time, and the line never said why.
    ///
    /// Seen red 2026-11-28 against the settle_by_itself that re-fetched while an Install waited: "an
    /// Install waiting on an unreachable manifest fetched it again at once: Running(...)".
    #[test]
    fn an_offline_install_waits_a_minute_between_tries() {
        let v = "v0.1596.0";
        let offline = phone::Vetted::Unreachable("HTTP error: offline".into());
        let mut u = waiting_on_phone(v, InstallMode::AskFirst, offline.clone());
        u.install_when_checked = Some(v.to_string());
        for _ in 0..3 {
            u.poll();
            assert_eq!(u.release_check, ReleaseCheck::Done(v.into(), offline.clone()), "an Install waiting on an unreachable manifest fetched it again at once: {:?}", u.release_check);
        }
        assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.check_unreachable"), "the line does not say the record could not be read");
        assert!(staged(v).is_empty(), "nothing may install while the manifest cannot be read");
    }

    /// INSTALL READS THE MANIFEST AGAIN UNLESS IT WAS SIGNED (2026-11-28, the batch critic's third
    /// look): a manifest uploaded after an early check (the release's signing comes after its build)
    /// is used, a few kilobytes fetched again before Android is handed anything; a verdict of "signed"
    /// is kept.
    ///
    /// Seen red 2026-11-28 against the Install that trusted an early "no manifest": "Install handed the
    /// update over on an early \"no manifest\" without reading the manifest again: [(false, \"\")]".
    #[test]
    fn install_reads_the_manifest_again_unless_it_was_signed() {
        let v = "v0.1596.1";
        let mut u = waiting_on_phone(v, InstallMode::AskFirst, phone::Vetted::NoManifest);
        u.available_releases = vec![phone_release(v)];
        u.android.vet = vet_signed;
        u.install_downloaded();
        until_checked(&mut u);
        until_handed(&mut u);
        assert_eq!(
            staged(v),
            vec![(false, SIGNED.to_string())],
            "Install handed the update over on an early \"no manifest\" without reading the manifest again: {:?}",
            staged(v)
        );
    }

    /// A VERSION MISSING FROM THE RELEASE LIST IS UNREACHABLE, NOT UNSIGNED (2026-11-28, the batch
    /// critic's third look): with no release entry the app cannot know whether it carries a signed
    /// manifest, so it says it could not read one, and nothing installs without the hash on a guess.
    ///
    /// Seen red 2026-11-28 against the start_release_check that asked about no entry at all: "a version
    /// missing from the release list was taken for one without a manifest: Done(..., NoManifest)".
    #[test]
    fn a_version_missing_from_the_release_list_is_unreachable_not_unsigned() {
        let v = "v0.1596.2";
        let mut u = waiting_on_phone(v, InstallMode::AskFirst, phone::Vetted::NoManifest);
        u.android.vet = vet_no_manifest;
        u.start_release_check(v);
        until_checked(&mut u);
        assert!(
            matches!(&u.release_check, ReleaseCheck::Done(_, phone::Vetted::Unreachable(_))),
            "a version missing from the release list was taken for one without a manifest: {:?}",
            u.release_check
        );
    }

    /// "A SIGNED RECORD WAS SEEN" IS KEPT ACROSS A RESTART, AND UNSEEN BY DEFAULT (2026-11-28,
    /// config.json `update_signed_seen`).
    ///
    /// Seen red 2026-11-28 with apply_to_gui_state not reading it back: "the signed record seen came
    /// back unseen after a restart".
    #[test]
    fn the_signed_record_seen_is_kept_and_unseen_by_default() {
        assert!(!Updater::new("0.1578.0").signed_seen, "a fresh install has seen no signed record");
        let mut state = crate::gui::GuiState::default();
        state.updates.updater.signed_seen = true;
        let json = serde_json::to_string(&crate::config::AppConfig::from_gui_state(&state)).expect("serialize the config");
        let reloaded: crate::config::AppConfig = serde_json::from_str(&json).expect("read it back");
        let mut fresh = crate::gui::GuiState::default();
        reloaded.apply_to_gui_state(&mut fresh);
        assert!(fresh.updates.updater.signed_seen, "the signed record seen came back unseen after a restart");
        let old: crate::config::AppConfig = serde_json::from_str("{}").expect("a config from before the setting parses");
        assert!(!old.update_signed_seen, "a config from before the setting has seen no signed record");
    }

    /// ONCE A SIGNED RECORD WAS SEEN, A RELEASE WITHOUT ONE IS SUSPECT (2026-11-28, the orchestrator's
    /// call on the batch critic's third look; the operator may overrule): a release check that finds a
    /// signed manifest listing the APK marks the phone; after that, a release without such a record is
    /// neither downloaded nor installed by itself, and its line warns plainly before any asked install
    /// (`app_update.suspect_unsigned`, `suspect_offer`) instead of the ordinary fallback words.
    ///
    /// Seen red 2026-11-28 before the rule: "a signed record listing the APK did not mark the phone";
    /// and in a RED-CHECK with the mark kept but suspect releases treated as ordinary ones: "after a
    /// signed record was seen, a release without one was not marked suspect:
    /// Some((\"app_update.fallback_unverified\", ...))".
    #[test]
    fn once_a_signed_record_was_seen_a_release_without_one_is_suspect() {
        let v = "v0.1596.3";
        let mut u = waiting_on_phone(v, InstallMode::AskFirst, phone::Vetted::NoManifest);
        u.release_check = ReleaseCheck::Running(v.to_string());
        u.tx.send(UpdateMsg::Checked(v.to_string(), phone::Vetted::Signed(SIGNED.into()))).unwrap();
        u.poll();
        assert!(u.signed_seen, "a signed record listing the APK did not mark the phone");

        let v = "v0.1596.4";
        let mut u = waiting_on_phone(v, InstallMode::ByItself, phone::Vetted::NotListed);
        u.signed_seen = true;
        u.poll();
        assert_eq!(
            u.note_shown().map(|(k, _)| k),
            Some("app_update.suspect_unsigned"),
            "after a signed record was seen, a release without one was not marked suspect: {:?}",
            u.note_shown()
        );
        assert!(!u.installs_without_asking(v), "a suspect release must never install by itself");

        let mut u = offered_on_phone("v0.1596.5", InstallMode::ByItself, phone::Vetted::NoManifest);
        u.signed_seen = true;
        u.poll();
        assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.suspect_offer"), "a suspect offer must warn: {:?}", u.note_shown());
        assert!(matches!(u.state, UpdateState::Available { .. }), "a suspect release must not download by itself: {:?}", u.state);
    }

    /// A SUSPECT RELEASE IS HANDED OVER ONLY AFTER ITS WARNING WAS ON THE LINE (2026-11-28, the
    /// orchestrator's call on the batch critic's third look): an Install tapped while the release
    /// check was still running, on a phone that has seen signed releases, shows the warning when the
    /// check finds no signed record, and hands Android nothing; the next Install, with the warning in
    /// front of the person, asks Android (the record read again first).
    ///
    /// Seen red 2026-11-28 in a RED-CHECK with suspect releases treated as ordinary ones: "a suspect
    /// release was handed to Android before its warning was on the line".
    #[test]
    fn a_suspect_release_is_handed_over_only_after_its_warning() {
        let v = "v0.1596.6";
        let mut u = waiting_on_phone(v, InstallMode::AskFirst, phone::Vetted::NoManifest);
        u.signed_seen = true;
        u.available_releases = vec![phone_release(v)];
        u.android.vet = vet_no_manifest;
        u.release_check = ReleaseCheck::Running(v.to_string());
        u.install_downloaded();
        u.tx.send(UpdateMsg::Checked(v.to_string(), phone::Vetted::NoManifest)).unwrap();
        u.poll();
        assert!(!u.handing && staged(v).is_empty(), "a suspect release was handed to Android before its warning was on the line: {:?}", staged(v));
        assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.suspect_unsigned"), "the warning is not on the line: {:?}", u.note_shown());
        u.install_downloaded();
        until_checked(&mut u);
        until_handed(&mut u);
        assert_eq!(staged(v), vec![(false, String::new())], "Install after the warning did not ask Android: {:?}", staged(v));
    }

    #[test]
    fn test_is_newer() {
        assert!(is_newer("0.53.0", "0.52.0"));
        assert!(is_newer("1.0.0", "0.99.99"));
        assert!(is_newer("0.52.1", "0.52.0"));
        assert!(!is_newer("0.52.0", "0.52.0"));
        assert!(!is_newer("0.51.0", "0.52.0"));
        assert!(!is_newer("0.52.0", "0.53.0"));
    }
}

/// Smaller updates through the updater and the phone's folder (2026-11-28, data_sync.rs).
#[cfg(all(test, feature = "native"))]
#[path = "updater/smaller_tests.rs"]
mod smaller_tests;

/// The smaller update vouched for by the update APK's certificate (2026-12-04, BUG-460).
#[cfg(all(test, feature = "native"))]
#[path = "updater/update_apk_tests.rs"]
mod update_apk_tests;

#[cfg(all(test, feature = "native"))]
#[path = "updater/charging_tests.rs"]
mod charging_tests;

#[cfg(all(test, feature = "native"))]
#[path = "updater/often_tests.rs"]
mod often_tests;

#[cfg(all(test, feature = "native"))]
#[path = "updater/notes_tests.rs"]
mod notes_tests;

#[cfg(all(test, feature = "native"))]
#[path = "updater/mirror_tests.rs"]
mod mirror_tests;
