//! "Only while charging" (2026-11-29; src/updater/power.rs, docs/design/platforms.md "The rest of the
//! approved list"): a download or an install the updater starts by itself waits for the charger, a
//! download by itself stops cleanly when the charger comes out, and a person's own Download or Install
//! goes ahead whatever the charger says.

use super::*;
use crate::updater::test_server::{serve, sha256_hex, Mode};

fn plugged_in() -> bool {
    true
}

fn on_battery() -> bool {
    false
}

static HANDED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn stage_recorded(version: &str, _: bool, _: &str) -> Result<phone::Handoff, phone::Refusal> {
    HANDED.lock().unwrap().push(version.to_string());
    Ok(phone::Handoff::Staged)
}

fn handed(version: &str) -> bool {
    HANDED.lock().unwrap().iter().any(|v| v == version)
}

/// "Android" for these tests: on Wi-Fi, the screen off, nothing real streamed.
fn test_android() -> phone::Android {
    phone::Android {
        stage: stage_recorded,
        commit: || Ok(()),
        abandon: || {},
        answer: || None,
        metered: || false,
        screen_on: || false,
        tell_updating: |_| {},
        clear: || {},
        vet: |_, _, _| phone::Vetted::NoManifest,
        plan: |_| Ok(None),
        waiting: |_| None,
        inspect: |_, _| Err(phone::Refusal::UpdateApkRefused("this test inspects no update APK".into())),
    }
}

fn no_releases() -> Result<Vec<ReleaseInfo>, String> {
    Ok(Vec::new())
}

/// A phone release carrying the APK and its checksum.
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

const SIGNED: &str = "5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1e5ab1";

/// A phone updater installing by itself with `version` offered and its signed record read.
fn offered(version: &str, charging_only: bool, power: fn() -> bool) -> Updater {
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Phone;
    u.feed = no_releases;
    u.android = test_android();
    u.hold_gate = |_| hold::Read::NoHold;
    u.install_mode = InstallMode::ByItself;
    u.charging_only = charging_only;
    u.power = power;
    u.available_releases = vec![phone_release(version)];
    u.evaluate_update();
    assert!(matches!(u.state, UpdateState::Available { .. }), "the release was not offered: {:?}", u.state);
    u.release_check = ReleaseCheck::Done(version.to_string(), phone::Vetted::Signed(SIGNED.into()));
    u
}

/// On this desktop the phone's updates folder does not exist, so a download started stops at once
/// and says so: that it stopped shows it started.
fn started(u: &Updater) -> bool {
    matches!(u.state, UpdateState::Failed { key: "app_update.phone_only", .. })
}

/// A DOWNLOAD BY ITSELF WAITS FOR THE CHARGER WHEN "ONLY WHILE CHARGING" IS ON: on battery it is
/// offered with its size and why it waits, and asked again in a minute, not on every poll; on the
/// charger it downloads; with the setting off it downloads on battery too; and the person's own
/// Download goes ahead on battery.
///
/// Seen red 2026-11-29 with settle_by_itself not asking about the charger: "on battery, with Only
/// while charging on, it downloaded on its own".
#[test]
fn a_download_by_itself_waits_for_the_charger() {
    let mut u = offered("v0.1599.0", true, on_battery);
    u.poll();
    assert!(!started(&u), "on battery, with Only while charging on, it downloaded on its own: {:?}", u.state);
    assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.offer_charging"), "the line does not say it waits for the charger");
    let words = crate::gui::bottom_strip::update_offer::sentence(&u);
    assert!(words.contains("161.2 MB") && words.contains("charg"), "the offer must name its size and why it waits: {words}");
    assert!(u.next_network_check.is_some_and(|t| t > std::time::Instant::now() + std::time::Duration::from_secs(30)), "it would ask again on the next poll, not in a minute");
    u.download_version("v0.1599.0");
    assert!(started(&u), "the person's own Download must go ahead on battery: {:?}", u.state);

    let mut u = offered("v0.1599.1", true, plugged_in);
    u.poll();
    assert!(started(&u), "on the charger it did not download by itself: {:?}", u.state);

    let mut u = offered("v0.1599.2", false, on_battery);
    u.poll();
    assert!(started(&u), "with Only while charging off it waited for the charger: {:?}", u.state);
}

/// A phone updater installing by itself with `version` downloaded, checked and waiting.
fn waiting(version: &str, charging_only: bool, power: fn() -> bool) -> Updater {
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Phone;
    u.feed = no_releases;
    u.android = test_android();
    u.hold_gate = |_| hold::Read::NoHold;
    u.install_mode = InstallMode::ByItself;
    u.charging_only = charging_only;
    u.power = power;
    u.state = UpdateState::Ready { version: version.to_string() };
    u.release_check = ReleaseCheck::Done(version.to_string(), phone::Vetted::Signed(SIGNED.into()));
    u
}

fn until_handed(u: &mut Updater) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    u.poll();
    while u.handing && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
        u.poll();
    }
    u.poll();
}

/// AN INSTALL BY ITSELF WAITS FOR THE CHARGER: the person left the app with the screen off, and on
/// battery nothing is handed to Android (asked again in a minute, not on every tick); on the charger
/// it is; the line says it installs on the charger; the person's own Install goes ahead on battery.
///
/// Seen red 2026-11-29 with install_if_away not asking about the charger: "on battery, with Only while
/// charging on, it was handed to Android by itself".
#[test]
fn an_install_by_itself_waits_for_the_charger() {
    let v = "v0.1599.3";
    let mut u = waiting(v, true, on_battery);
    u.left_app(false);
    until_handed(&mut u);
    assert!(!handed(v), "on battery, with Only while charging on, it was handed to Android by itself");
    assert!(u.next_power_check.is_some(), "the charger is asked again on every tick, not once a minute");
    let words = crate::gui::bottom_strip::update_offer::sentence(&u);
    assert!(words.contains("charg"), "the line does not say it installs on the charger: {words}");
    u.install_downloaded();
    until_handed(&mut u);
    assert!(handed(v), "the person's own Install must go ahead on battery");

    let v = "v0.1599.4";
    let mut u = waiting(v, true, plugged_in);
    u.left_app(false);
    until_handed(&mut u);
    assert!(handed(v), "on the charger it was not installed by itself");
}

/// A DOWNLOAD BY ITSELF STOPPED OFF THE CHARGER WAITS FOR IT: offered again, saying it waits for the
/// charger, not a failed download with Try again.
///
/// Seen red 2026-11-29 with the stop taken for a failed download: "a download stopped off the charger
/// was shown as failed".
#[test]
fn a_download_stopped_off_the_charger_waits_for_it() {
    let v = "v0.1599.5";
    let mut u = offered(v, true, plugged_in);
    u.state = UpdateState::Downloading { version: v.to_string(), progress: 0.4 };
    u.tx.send(UpdateMsg::Failed(phone::UNPLUGGED_KEY, String::new())).unwrap();
    u.poll();
    assert!(matches!(&u.state, UpdateState::Available { version, .. } if version == v), "a download stopped off the charger was shown as failed: {:?}", u.state);
    assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.offer_charging"));
}

/// Run a phone download and say what it answered (progress left out).
fn answers(d: PhoneDownload) -> Vec<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let reply = Reply { tx, waker: Waker::default() };
    phone_download(d, &reply);
    rx.try_iter()
        .filter(|m| !matches!(m, UpdateMsg::DownloadProgress(_)))
        .map(|m| match m {
            UpdateMsg::Applied(v) => format!("Applied({v})"),
            UpdateMsg::Failed(k, _) => format!("Failed({k})"),
            _ => "other".to_string(),
        })
        .collect()
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// THE DOWNLOAD STOPS CLEANLY WHEN THE CHARGER COMES OUT: asked every 8 MiB, it stops off the charger
/// with the charger's own word (not mobile data's, not a failure), its part kept to continue; on the
/// charger the same download completes.
///
/// Seen red 2026-11-29 with the download not asking about the charger: "the download went on off the
/// charger: [\"Applied(v0.1599.6)\"]".
#[test]
fn the_download_stops_cleanly_when_the_charger_comes_out() {
    let apk: Vec<u8> = (0..9 * 1024 * 1024u32).map(|i| (i % 251) as u8).collect();
    let tag = "v0.1599.6";
    let sum = format!("{}  {}\n", sha256_hex(&apk), phone::APK_NAME);
    let server = serve(vec![(leak(format!("/{tag}/apk")), apk.clone()), (leak(format!("/{tag}/apk.sha256")), sum.into_bytes())], Mode::Ranges);
    let run = |charging: fn() -> bool, dir: &humanity_core::test_temp::TempPath| {
        answers(PhoneDownload {
            ver: tag.into(),
            apk_urls: vec![format!("{}/{tag}/apk", server.base)],
            sum_url: format!("{}/{tag}/apk.sha256", server.base),
            whole_size: apk.len() as u64,
            folder: dir.path().to_path_buf(),
            planned: None,
            job: None,
            sources: vec![server.base.clone()],
            plan_fn: |_| Ok(None),
            inspect_fn: |_, _| Err(phone::Refusal::UpdateApkRefused("this test inspects no update APK".into())),
            gate_fn: |_| hold::Read::NoHold,
            metered: || false,
            watch_network: false,
            charging: Some(charging),
            notes: NotesJob::default(),
            notes_sha: None,
        })
    };
    let dir = humanity_core::test_temp::dir("charging_stop");
    let got = run(on_battery, &dir);
    assert_eq!(got, vec![format!("Failed({})", phone::UNPLUGGED_KEY)], "the download went on off the charger: {got:?}");
    let part = dir.path().join(format!("{}.part", phone::file_name(tag)));
    assert!(std::fs::metadata(&part).is_ok_and(|m| m.len() >= 8 * 1024 * 1024), "the part was not kept to continue on the charger");
    let dir = humanity_core::test_temp::dir("charging_go");
    assert_eq!(run(plugged_in, &dir), vec![format!("Applied({tag})")]);
}

/// "ONLY WHILE CHARGING" IS KEPT ACROSS A RESTART AND OFF BY DEFAULT (a fresh install, and a config
/// from before the setting): updates reach people soon unless they choose to save battery.
///
/// Seen red 2026-11-29 with the setting left out of config.json: "Only while charging came back off
/// after a restart".
#[test]
fn only_while_charging_is_kept_and_off_by_default() {
    assert!(!Updater::new("0.1578.0").charging_only, "a fresh install must not wait for the charger");
    let mut state = crate::gui::GuiState::default();
    state.updates.updater.charging_only = true;
    let json = serde_json::to_string(&crate::config::AppConfig::from_gui_state(&state)).expect("serialize the config");
    let reloaded: crate::config::AppConfig = serde_json::from_str(&json).expect("read it back");
    let mut fresh = crate::gui::GuiState::default();
    reloaded.apply_to_gui_state(&mut fresh);
    assert!(fresh.updates.updater.charging_only, "Only while charging came back off after a restart");
    let old: crate::config::AppConfig = serde_json::from_str("{}").expect("a config from before the setting parses");
    assert!(!old.update_charging_only);
}
