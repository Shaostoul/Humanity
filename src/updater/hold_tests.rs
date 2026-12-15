//! Holding back a bad release, the updater's side (hold.rs, 2026-11-28): reading the holds the release
//! list shows, remembering them, and obeying them on the desktop and the phone alike.

use super::*;
use crate::updater::{ReleaseAsset, UpdateMsg, UpdateState, UpdateTarget, Updater};
use humanity_protocol::release_hold::ReleaseHold;

fn release(tag: &str, with_hold: bool) -> ReleaseInfo {
    let asset = |name: &str| ReleaseAsset { name: name.into(), browser_download_url: format!("https://example.invalid/{tag}/{name}"), size: 1 };
    let mut assets = vec![asset(super::super::phone::APK_NAME), asset(super::super::phone::APK_SUM_NAME)];
    if with_hold {
        assets.push(asset(HOLD_NAME));
        assets.push(asset(HOLD_SIG_NAME));
    }
    ReleaseInfo { tag_name: tag.into(), name: tag.into(), body: String::new(), published_at: String::new(), assets, prerelease: false, draft: false }
}

fn no_releases() -> Result<Vec<ReleaseInfo>, String> {
    Ok(Vec::new())
}

/// A phone updater at `current` holding `releases`, its holds read by `reader`.
fn phone(current: &str, releases: Vec<ReleaseInfo>, reader: super::super::HoldReader) -> Updater {
    let mut u = Updater::new(current);
    u.target = UpdateTarget::Phone;
    u.feed = no_releases;
    u.hold_reader = reader;
    u.tx.send(UpdateMsg::Releases(releases)).unwrap();
    u
}

/// Poll until the holds being read have answered (at most two seconds).
fn until_read(u: &mut Updater) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    u.poll();
    while !u.holds_pending.is_empty() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
        u.poll();
    }
    u.poll();
}

fn statement(version: &str, held: bool, reason: &str, issued_at: u64) -> ReleaseHold {
    ReleaseHold::new(version, held, reason, issued_at)
}

fn holds_1580(listed: Vec<(String, String, String)>) -> Vec<(String, Read)> {
    listed.into_iter().map(|(v, _, _)| (v.clone(), Read::Checked(statement(&v, true, "The chat page closes on start.", 100)))).collect()
}

fn forged(listed: Vec<(String, String, String)>) -> Vec<(String, Read)> {
    listed.into_iter().map(|(v, _, _)| (v, Read::Invalid("ed25519 signature verification FAILED".into()))).collect()
}

fn unreachable(listed: Vec<(String, String, String)>) -> Vec<(String, Read)> {
    listed.into_iter().map(|(v, _, _)| (v, Read::Unreachable("timed out".into()))).collect()
}

fn lifted(listed: Vec<(String, String, String)>) -> Vec<(String, Read)> {
    listed.into_iter().map(|(v, _, _)| (v.clone(), Read::Checked(statement(&v, false, "", 200)))).collect()
}

/// A HELD RELEASE IS NEITHER OFFERED NOR INSTALLED, AND THE LINE SAYS WHY: v0.1580.0 carries a hold
/// signed with the release keys, so the phone offers v0.1579.0 instead (the newest release not held),
/// and at v0.1579.0 it offers nothing and the line says v0.1580.0 was held back, with the reason.
///
/// Seen red 2026-11-28 with evaluate_update not asking may_install: "the held v0.1580.0 was offered".
#[test]
fn a_held_release_is_neither_offered_nor_installed() {
    let mut u = phone("0.1578.0", vec![release("v0.1580.0", true), release("v0.1579.0", false)], holds_1580);
    until_read(&mut u);
    match &u.state {
        UpdateState::Available { version, .. } => assert_eq!(version, "v0.1579.0", "the held v0.1580.0 was offered"),
        other => panic!("the release not held was not offered: {other:?}"),
    }
    let mut u = phone("0.1579.0", vec![release("v0.1580.0", true), release("v0.1579.0", false)], holds_1580);
    until_read(&mut u);
    assert_eq!(u.state, UpdateState::UpToDate, "the held v0.1580.0 was offered: {:?}", u.state);
    assert!(u.offer_shown(), "the line does not say a version was held back");
    let words = crate::gui::bottom_strip::update_offer::held_words(u.held_shown().expect("the hold shown"));
    assert!(words.contains("v0.1580.0") && words.contains("The chat page closes on start."), "the line's words: {words}");
    u.dismiss_held();
    assert!(!u.offer_shown(), "Close did not hide the line");
    assert!(u.newest_held().is_some(), "Settings must still say it after the line's Close");
    u.download_version("v0.1580.0");
    assert!(!matches!(u.state, UpdateState::Downloading { .. } | UpdateState::Failed { .. }), "the version picker downloaded a held release: {:?}", u.state);
}

/// A HELD VERSION ALREADY DOWNLOADED IS NEVER INSTALLED: a hold read while v0.1580.0 waits for Install
/// takes it off (its download deleted on a phone), and neither Install nor leaving the app hands it to
/// Android.
///
/// Seen red 2026-11-28 with holds_read not obeying the holds: "a held version still waits for
/// Install: Ready { ... }".
#[test]
fn a_held_version_already_downloaded_is_never_installed() {
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Phone;
    u.feed = no_releases;
    u.available_releases = vec![release("v0.1580.0", true)];
    u.state = UpdateState::Ready { version: "v0.1580.0".into() };
    // The hold is read while the version waits for Install.
    u.tx.send(UpdateMsg::Holds(vec![("0.1580.0".into(), Read::Checked(statement("0.1580.0", true, "", 100)))])).unwrap();
    u.poll();
    assert!(!matches!(u.state, UpdateState::Ready { .. }), "a held version still waits for Install: {:?}", u.state);
    u.state = UpdateState::Ready { version: "v0.1580.0".into() };
    u.install_downloaded();
    u.left_app(false);
    assert!(!u.handing, "a held version was handed to Android");
}

/// A HOLD LISTED BUT NOT YET READ OFFERS NOTHING, AND ONE THAT CANNOT BE READ KEEPS WAITING: the
/// release waits until its hold answers, so nothing installs on a guess; a hold that could not be
/// fetched stays waiting until the next check reads it.
///
/// Seen red 2026-11-28 with holds_pending ignored by may_install: "a release whose hold could not be
/// read was offered".
#[test]
fn a_hold_not_yet_read_offers_nothing() {
    let mut u = phone("0.1578.0", vec![release("v0.1580.0", true)], unreachable);
    until_read(&mut u);
    assert_eq!(u.state, UpdateState::UpToDate, "a release whose hold could not be read was offered: {:?}", u.state);
    assert_eq!(u.holds_pending, vec!["0.1580.0".to_string()], "the unread hold stopped waiting");
}

/// A HOLD THAT DOES NOT CHECK OUT HOLDS NOTHING: nobody without the release keys can hold back a good
/// release, so a forged file is ignored and the release is offered as usual.
///
/// Seen red 2026-11-28 with an Invalid read kept waiting like an unreachable one: "a forged hold left
/// the release waiting: [\"0.1580.0\"]".
#[test]
fn a_forged_hold_holds_nothing() {
    let mut u = phone("0.1578.0", vec![release("v0.1580.0", true)], forged);
    until_read(&mut u);
    assert!(u.may_install("v0.1580.0"), "a forged hold left the release waiting: {:?}", u.holds_pending);
    assert!(matches!(&u.state, UpdateState::Available { version, .. } if version == "v0.1580.0"), "a forged hold held back a good release: {:?}", u.state);
}

/// A HOLD SEEN IS REMEMBERED, AND ONLY A NEWER SIGNED STATEMENT LIFTS IT: a later release list without
/// the file (a mirror that dropped it) still holds the release; a lift signed later frees it; and the
/// statements are kept across a restart with the settings.
///
/// Seen red 2026-11-28 with read_holds forgetting the holds it had read: "a mirror dropping the hold
/// freed the release".
#[test]
fn a_hold_seen_is_remembered_until_a_newer_statement_lifts_it() {
    let mut u = phone("0.1578.0", vec![release("v0.1580.0", true)], holds_1580);
    until_read(&mut u);
    u.tx.send(UpdateMsg::Releases(vec![release("v0.1580.0", false)])).unwrap();
    until_read(&mut u);
    assert_eq!(u.state, UpdateState::UpToDate, "a mirror dropping the hold freed the release: {:?}", u.state);
    assert!(u.take_unsaved(), "a hold read was not saved with the settings");

    let mut state = crate::gui::GuiState::default();
    state.updates.updater.holds = u.holds.clone();
    let json = serde_json::to_string(&crate::config::AppConfig::from_gui_state(&state)).unwrap();
    let mut fresh = crate::gui::GuiState::default();
    serde_json::from_str::<crate::config::AppConfig>(&json).unwrap().apply_to_gui_state(&mut fresh);
    assert_eq!(fresh.updates.updater.holds, u.holds, "the holds came back otherwise after a restart");
    assert!(serde_json::from_str::<crate::config::AppConfig>("{}").unwrap().update_holds.is_empty());

    u.hold_reader = lifted;
    u.tx.send(UpdateMsg::Releases(vec![release("v0.1580.0", true)])).unwrap();
    until_read(&mut u);
    assert!(matches!(&u.state, UpdateState::Available { version, .. } if version == "v0.1580.0"), "a lift signed later did not free the release: {:?}", u.state);
}

/// What a read statement holds, and what is remembered: the latest statement about a release counts;
/// another release's statement copied onto this one says nothing; the gate goes on for no hold, a lift
/// or a forged hold, stops for a hold, and waits for one it could not read.
#[test]
fn the_latest_statement_about_a_release_counts() {
    let mut known = Vec::new();
    assert!(remember(&mut known, statement("0.1580.0", true, "bad", 100)));
    assert!(!remember(&mut known, statement("0.1580.0", false, "", 50)), "an older statement changed the hold");
    assert!(held(&known, "v0.1580.0").is_some());
    assert!(remember(&mut known, statement("0.1580.0", false, "", 150)));
    assert!(held(&known, "v0.1580.0").is_none(), "a later lift did not count");
    assert_eq!(judge("v0.1581.0", Ok(statement("0.1580.0", true, "", 1))), Read::Invalid("the hold is about 0.1580.0, not v0.1581.0".into()));
    assert!(matches!(judge("v0.1580.0", Ok(statement("0.1580.0", true, "", 1))), Read::Checked(_)));
    let listed = listed(&[release("v0.1580.0", true), release("v0.1579.0", false)]);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].0, "0.1580.0");
    assert_eq!(gate(&Read::NoHold), Gate::Go);
    assert_eq!(gate(&Read::Invalid("forged".into())), Gate::Go);
    assert_eq!(gate(&Read::Checked(statement("0.1580.0", false, "", 2))), Gate::Go);
    assert!(matches!(gate(&Read::Checked(statement("0.1580.0", true, "", 2))), Gate::Held(_)));
    assert_eq!(gate(&Read::Unreachable("timed out".into())), Gate::Wait("timed out".into()));
}

// ---- The gate before every download, hand-off and swap, and the hourly read in every step
// (2026-11-29, the critic's first and third findings), through the updater's real flow.

/// Versions "Android" was handed in these tests (a stage that records and stages nothing).
static HANDED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn stage_recorded(version: &str, _: bool, _: &str) -> Result<super::super::phone::Handoff, super::super::phone::Refusal> {
    HANDED.lock().unwrap().push(version.to_string());
    Ok(super::super::phone::Handoff::Staged)
}

fn handed(version: &str) -> bool {
    HANDED.lock().unwrap().iter().any(|v| v == version)
}

fn test_android() -> super::super::phone::Android {
    super::super::phone::Android {
        stage: stage_recorded,
        commit: || Ok(()),
        abandon: || {},
        answer: || None,
        metered: || false,
        screen_on: || false,
        tell_updating: |_| {},
        clear: || {},
        vet: |_, _, _| super::super::phone::Vetted::NoManifest,
        plan: |_| Ok(None),
        waiting: |_| None,
        inspect: |_, _| Err(super::super::phone::Refusal::UpdateApkRefused("this test inspects no update APK".into())),
    }
}

fn gate_held(version: &str) -> Read {
    Read::Checked(statement(version.trim_start_matches('v'), true, "The chat page closes on start.", 300))
}

fn gate_unreadable(_: &str) -> Read {
    Read::Unreachable("timed out".into())
}

/// A phone at 0.1578.0, `version` downloaded and waiting, its signed record read, installing by
/// itself, its hold read through `gate`.
fn waiting_phone(version: &str, gate: super::super::HoldGate) -> Updater {
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Phone;
    u.feed = no_releases;
    u.android = test_android();
    u.hold_gate = gate;
    u.state = UpdateState::Ready { version: version.into() };
    u.release_check = super::super::ReleaseCheck::Done(version.into(), super::super::phone::Vetted::Signed("5ab1".repeat(16).as_str().into()));
    u
}

/// Poll until a hand-off under way has answered (at most two seconds).
fn until_handed(u: &mut Updater) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    u.poll();
    while u.handing && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
        u.poll();
    }
    u.poll();
}

/// A HOLD PUBLISHED AFTER THE DOWNLOAD STOPS THE INSTALL BY ITSELF: the version was downloaded
/// before the hold existed (the list read then showed none), and the person leaves the app with the
/// screen off; the hand-off reads the release's hold afresh first, finds it held, hands Android
/// nothing, and the line says it was held back.
///
/// Seen red 2026-11-29 against the hand-off without the gate: "a release held after its download was
/// handed to Android".
#[test]
fn a_hold_published_after_the_download_stops_the_install() {
    let v = "v0.1597.0";
    let mut u = waiting_phone(v, gate_held);
    u.left_app(false);
    until_handed(&mut u);
    assert!(!handed(v), "a release held after its download was handed to Android");
    assert!(!matches!(u.state, UpdateState::Ready { .. }), "the held version still waits for Install: {:?}", u.state);
    assert!(u.held_shown().is_some_and(|h| h.version == "0.1597.0"), "the line does not say it was held back");
}

/// A HOLD THAT CANNOT BE READ AT THE HAND-OFF HOLDS THE INSTALL, AND IT IS TRIED AGAIN LATER, NOT ON
/// EVERY TICK: nothing is handed over, the line says why it waits, and the next tick while away does
/// not try again before the minute is up.
///
/// Seen red 2026-11-29 against the hand-off without the gate: "a release whose hold could not be read
/// was handed to Android".
#[test]
fn a_hold_that_cannot_be_read_holds_the_install() {
    let v = "v0.1597.1";
    let mut u = waiting_phone(v, gate_unreadable);
    u.left_app(false);
    until_handed(&mut u);
    assert!(!handed(v), "a release whose hold could not be read was handed to Android");
    assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.hold_unreadable"), "the line does not say why it waits");
    u.install_if_away();
    assert!(!u.handing, "it tried again on the next tick, not after a minute");
}

/// THE HOLDS ARE READ EVERY HOUR IN EVERY STEP: a phone whose version is downloaded and waiting (a
/// step in which the regular check, which reads the release list, does not run) reads the list's holds
/// on the hour, finds its version held, and drops it.
///
/// Seen red 2026-11-29 against the poll that read holds only with the regular check: "a version held
/// while it waited for Install still waits: Ready { ... }".
#[test]
fn the_holds_are_read_every_hour_in_every_step() {
    fn feed_with_hold() -> Result<Vec<ReleaseInfo>, String> {
        Ok(vec![release("v0.1597.2", true)])
    }
    let mut u = waiting_phone("v0.1597.2", |_| Read::NoHold);
    u.feed = feed_with_hold;
    u.hold_reader = holds_1580;
    u.hold_read_every = std::time::Duration::ZERO;
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    u.poll();
    while matches!(u.state, UpdateState::Ready { .. }) && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
        u.poll();
    }
    assert!(!matches!(u.state, UpdateState::Ready { .. }), "a version held while it waited for Install still waits: {:?}", u.state);
}

/// A desktop release (the four platform binaries), with or without a hold.
fn desktop_release(tag: &str, with_hold: bool) -> ReleaseInfo {
    let asset = |name: &str| ReleaseAsset { name: name.into(), browser_download_url: format!("https://example.invalid/{tag}/{name}"), size: 2_000_000 };
    let mut assets: Vec<ReleaseAsset> = ["HumanityOS-windows-x64.exe", "HumanityOS-linux-x64", "HumanityOS-macos-arm64", "HumanityOS-macos-x64", "release-manifest.json", "release-manifest.json.sig.json"].iter().map(|n| asset(n)).collect();
    if with_hold {
        assets.push(asset(HOLD_NAME));
        assets.push(asset(HOLD_SIG_NAME));
    }
    ReleaseInfo { tag_name: tag.into(), name: tag.into(), body: String::new(), published_at: String::new(), assets, prerelease: false, draft: false }
}

/// THE DESKTOP NEVER DOWNLOADS A RELEASE HELD MEANWHILE: a desktop left at an offer reads the hold
/// afresh as its download starts, finds it held, downloads and swaps nothing, and remembers it.
///
/// Seen red 2026-11-29 against download_and_apply without the gate: "a desktop went on with a release
/// held meanwhile: Failed { ... }" (it went on to the signed record, which this test's release has no
/// address for).
#[test]
fn the_desktop_never_downloads_a_release_held_meanwhile() {
    let v = "v0.1597.3";
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Desktop;
    u.feed = no_releases;
    u.hold_gate = gate_held;
    u.available_releases = vec![desktop_release(v, false)];
    u.state = UpdateState::Available { version: v.into(), download_url: String::new(), release_notes: String::new(), asset_size: 2_000_000 };
    u.download_version(v);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while matches!(u.state, UpdateState::Downloading { .. }) && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
        u.poll();
    }
    assert!(!matches!(u.state, UpdateState::Downloading { .. } | UpdateState::Ready { .. } | UpdateState::Failed { .. }), "a desktop went on with a release held meanwhile: {:?}", u.state);
    assert!(!u.may_install(v), "the hold found at the download was not remembered");
}

/// THE VERSION PICKER NEVER INSTALLS A HELD RELEASE, OLDER ONES INCLUDED: a desktop that moved past
/// v0.1597.4 still reads and keeps its hold, so the picker cannot put it back in.
///
/// Seen red 2026-11-29 against the read_holds that read only releases newer than the one running: "the
/// picker downloaded the held, older v0.1597.4: Downloading { ... }".
#[test]
fn the_version_picker_never_installs_a_held_release() {
    let mut u = Updater::new("0.1597.5");
    u.target = UpdateTarget::Desktop;
    u.feed = no_releases;
    u.hold_reader = holds_1580;
    u.hold_gate = |_| Read::NoHold;
    u.tx.send(UpdateMsg::Releases(vec![desktop_release("v0.1597.5", false), desktop_release("v0.1597.4", true)])).unwrap();
    until_read(&mut u);
    u.download_version("v0.1597.4");
    assert!(!matches!(u.state, UpdateState::Downloading { .. }), "the picker downloaded the held, older v0.1597.4: {:?}", u.state);
    assert!(!u.may_install("v0.1597.4"));
}

/// AN UNREADABLE HOLD NEVER DELETES A FINISHED DOWNLOAD (2026-11-29, the critic's second look: one
/// timed-out read during the hourly refresh deleted a download of up to 169 MB): the version waiting
/// stays waiting, and only its hand-off waits until the hold is read.
///
/// Seen red 2026-11-29 against obey_holds treating a pending hold as a hold: "an unreadable hold took
/// the waiting version away: UpToDate".
#[test]
fn an_unreadable_hold_never_deletes_a_finished_download() {
    fn feed_with_hold() -> Result<Vec<ReleaseInfo>, String> {
        Ok(vec![release("v0.1597.6", true)])
    }
    let v = "v0.1597.6";
    let mut u = waiting_phone(v, |_| Read::NoHold);
    u.feed = feed_with_hold;
    u.hold_reader = unreachable;
    u.hold_read_every = std::time::Duration::ZERO;
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    u.poll();
    while u.holds_pending.is_empty() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
        u.poll();
    }
    assert!(!u.holds_pending.is_empty(), "the hourly read never came back");
    assert!(matches!(&u.state, UpdateState::Ready { version } if version == v), "an unreadable hold took the waiting version away: {:?}", u.state);
    u.left_app(false);
    until_handed(&mut u);
    assert!(!handed(v), "a version whose hold could not be read was handed to Android");
}

/// A HAND-OFF WAITING ON AN UNREADABLE HOLD BACKS OFF: a minute, then two (2026-11-29, the critic's
/// second look: it tried every minute, without end).
///
/// Seen red 2026-11-29 with the wait fixed at a minute: "the second unreadable read waited 60 s again".
#[test]
fn a_hand_off_waiting_on_an_unreadable_hold_backs_off() {
    let v = "v0.1597.7";
    let mut u = waiting_phone(v, gate_unreadable);
    let mut waits = Vec::new();
    for _ in 0..2 {
        u.handing = true;
        u.tx.send(UpdateMsg::Handed(v.into(), true, Err(super::super::phone::Refusal::HoldUnreadable("timed out".into())))).unwrap();
        let before = std::time::Instant::now();
        u.poll();
        waits.push(u.hold_retry_at.map_or(0, |t| t.duration_since(before).as_secs()));
    }
    assert!(waits[0] >= 55 && waits[0] <= 61, "the first wait: {waits:?}");
    assert!(waits[1] >= 115, "the second unreadable read waited {} s again", waits[1]);
}

/// THE DESKTOP KEEPS ITS DOWNLOAD WHEN THE HOLD CANNOT BE READ BEFORE THE SWAP (2026-11-29, the
/// critic's second look: it was deleted): the finished download goes back to the part file, for the
/// next try to judge as it is; a hold that holds it deletes it; no hold lets the swap go on.
///
/// Seen red 2026-11-29 against the swap gate that deleted on any refusal: "an unreadable hold deleted
/// the finished download".
#[test]
fn the_desktop_keeps_its_download_when_the_hold_cannot_be_read_before_the_swap() {
    let dir = humanity_core::test_temp::dir("swap_gate");
    let (update, part) = (dir.path().join("HumanityOS.exe.update"), dir.path().join("HumanityOS.exe.update-0.1597.8.part"));
    let (tx, _rx) = std::sync::mpsc::channel();
    let reply = super::super::Reply { tx, waker: super::super::Waker::default() };
    std::fs::write(&update, b"the new exe").unwrap();
    assert!(super::super::swap_gate(gate_unreadable, "v0.1597.8", &reply, &update, &part).is_err());
    assert_eq!(std::fs::read(&part).ok().as_deref(), Some(&b"the new exe"[..]), "an unreadable hold deleted the finished download");
    std::fs::rename(&part, &update).unwrap();
    assert!(super::super::swap_gate(gate_held, "v0.1597.8", &reply, &update, &part).is_err());
    assert!(!update.exists() && !part.exists(), "a held release's download was kept");
    std::fs::write(&update, b"the new exe").unwrap();
    assert!(super::super::swap_gate(|_| Read::NoHold, "v0.1597.8", &reply, &update, &part).is_ok());
    assert!(update.exists());
}
