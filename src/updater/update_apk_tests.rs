//! The smaller update vouched for by the update APK itself (2026-12-04, BUG-460; data_sync.rs
//! `Vouch::UpdateApk`): a release with no signed manifest still downloads only what changed, the update
//! APK first, its certificate the installed app's, then the files the data manifest INSIDE it lists,
//! each checked against its hash there. And a "no signed manifest" answer is asked again once the
//! release list shows the release carrying one, and the line says what the download really is.

use super::*;
use crate::updater::data_sync::{self, DataFile};
use crate::updater::test_server::{serve, sha256_hex, Mode};

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn listed(path: &str, bytes: &[u8]) -> DataFile {
    DataFile { path: path.into(), size: bytes.len() as u64, sha256: sha256_hex(bytes), world: false, compiled_in: false, optional: false }
}

fn manifest_json(tag: &str, files: &[DataFile]) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({ "version": tag, "files": files })).unwrap()
}

/// A stand-in update APK: what `stand_in_inspect` reads back as UpdateInstall.java's answer, the
/// certificate's word, the APK's version name, then the data manifest inside it.
fn stand_in_apk(key: &str, version: &str, manifest: &[u8]) -> Vec<u8> {
    let mut bytes = format!("{key}\n{version}\n").into_bytes();
    bytes.extend_from_slice(manifest);
    bytes
}

/// The phone's `inspect` with the Java answer read out of a stand-in update APK ([`stand_in_apk`]),
/// through the same reading of that answer the phone uses ([`phone::parse_inspect`]).
fn stand_in_inspect(path: &std::path::Path, version: &str) -> Result<Vec<u8>, phone::Refusal> {
    let text = std::fs::read_to_string(path).map_err(|e| phone::Refusal::UpdateApkRefused(e.to_string()))?;
    let parts: Vec<String> = text.splitn(3, '\n').map(str::to_string).collect();
    phone::parse_inspect(&parts, version)
}

/// A phone release carrying the whole APK and its checksum, the update APK and its checksum, and the
/// data manifest; `signed` adds the signed release manifest and its signature.
fn release(tag: &str, signed: bool) -> ReleaseInfo {
    let asset = |name: &str, size: u64| ReleaseAsset { name: name.into(), browser_download_url: format!("https://example.invalid/{tag}/{name}"), size };
    let mut assets = vec![
        asset(phone::APK_NAME, 169_035_979),
        asset(phone::APK_SUM_NAME, 95),
        asset(data_sync::UPDATE_APK_NAME, 43_000_000),
        asset(data_sync::UPDATE_APK_SUM_NAME, 103),
        asset(&data_sync::data_manifest_name(tag), 1_000_000),
    ];
    if signed {
        assets.push(asset(MANIFEST_NAME, 900));
        assets.push(asset(MANIFEST_SIG_NAME, 5_000));
    }
    ReleaseInfo { tag_name: tag.into(), name: tag.into(), body: String::new(), published_at: String::new(), assets, prerelease: false, draft: false }
}

fn no_releases() -> Result<Vec<ReleaseInfo>, String> {
    Ok(Vec::new())
}

fn phone_updater(v: &str) -> Updater {
    fn stage(_: &str, _: bool, _: &str) -> Result<phone::Handoff, phone::Refusal> {
        Ok(phone::Handoff::Staged)
    }
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Phone;
    u.feed = no_releases;
    u.android = phone::Android {
        stage,
        commit: || Ok(()),
        abandon: || {},
        answer: || None,
        metered: || false,
        screen_on: || true,
        tell_updating: |_| {},
        clear: || {},
        vet: |_, _, _| phone::Vetted::NoManifest,
        plan: |_| Ok(None),
        waiting: |_| None,
        inspect: stand_in_inspect,
    };
    u.install_mode = InstallMode::AskFirst;
    u.available_releases = vec![release(v, false)];
    u.state = UpdateState::Available { version: v.into(), download_url: String::new(), release_notes: String::new(), asset_size: 169_035_979 };
    u
}

/// A RELEASE WITH NO SIGNED MANIFEST STILL PLANS THE SMALLER ROUTE, VOUCHED FOR BY ITS UPDATE APK:
/// the release carries the update APK, its checksum and the data manifest, and this run's release check
/// found no signed manifest; the plan is still the smaller update, the update APK's certificate to vouch
/// for it. With a signed manifest listing both parts, that manifest vouches as before; a release missing
/// a part, or whose smaller route was refused this run, takes the whole APK.
///
/// Seen red 2026-12-04 against plan_job taking the small route only with a signed manifest (the whole
/// 162.6 MiB APK for every release until the signed manifest came): "a release with no signed manifest
/// took the whole APK".
#[test]
fn with_no_signed_manifest_the_update_apk_vouches_for_the_smaller_route() {
    let v = "v0.1600.1";
    let mut u = phone_updater(v);
    u.release_check = ReleaseCheck::Done(v.into(), phone::Vetted::NoManifest);
    let job = u.plan_job(v).expect("a release with no signed manifest took the whole APK");
    match &job.vouch {
        data_sync::Vouch::UpdateApk { sum_url, size } => {
            assert!(sum_url.ends_with(data_sync::UPDATE_APK_SUM_NAME), "the update APK's checksum is read from {sum_url}");
            assert_eq!(*size, 43_000_000);
        }
        other => panic!("no signed manifest, yet the plan is vouched for by {other:?}"),
    }
    assert!(job.data_manifest_url.as_deref().is_some_and(|url| url.ends_with(&data_sync::data_manifest_name(v))));
    assert!(job.update_apk_url.as_deref().is_some_and(|url| url.ends_with(data_sync::UPDATE_APK_NAME)));

    let signed = phone::Signed { apk: "5ab1".repeat(16), update_apk: Some(("0b".repeat(32), 43_000_000)), data_manifest: Some((data_sync::data_manifest_name(v), "d0".repeat(32), 1_000_000)), program: None, notes: None };
    u.release_check = ReleaseCheck::Done(v.into(), phone::Vetted::Signed(signed));
    assert!(matches!(u.plan_job(v).map(|j| j.vouch), Some(data_sync::Vouch::Signed(_))), "a signed manifest listing both parts no longer vouches for them");
    u.release_check = ReleaseCheck::Done(v.into(), phone::Vetted::Signed("5ab1".repeat(16).as_str().into()));
    assert!(matches!(u.plan_job(v).map(|j| j.vouch), Some(data_sync::Vouch::UpdateApk { .. })), "a signed manifest listing only the whole APK left nothing to vouch for the parts");

    u.available_releases[0].assets.retain(|a| a.name != data_sync::UPDATE_APK_SUM_NAME);
    assert!(u.plan_job(v).is_none(), "a release without the update APK's checksum was planned");
    u.available_releases = vec![release(v, false)];
    u.smaller_refused = Some(v.into());
    assert!(u.plan_job(v).is_none(), "a refused smaller route was planned again");
}

/// What one run of the update APK's route needs: a server with the release's files, the app's folder
/// holding the running version's files, and the job.
struct Route {
    server: crate::updater::test_server::Server,
    root: humanity_core::test_temp::TempPath,
    tag: &'static str,
}

impl Route {
    /// The release `tag` changes data/words.txt to `new_words`; the update APK carries `inside` as its
    /// data manifest under the certificate word `key`; the server serves `served` as the file's bytes and
    /// `published` as the release's own data manifest.
    fn new(name: &str, key: &str, inside: &[u8], published: &[u8], served: &[u8]) -> Route {
        let tag = "v0.1600.2";
        let apk = stand_in_apk(key, tag.trim_start_matches('v'), inside);
        let sum = format!("{}  {}\n", sha256_hex(&apk), data_sync::UPDATE_APK_NAME);
        let server = serve(
            vec![
                (leak(format!("/{tag}/{}", data_sync::data_manifest_name(tag))), published.to_vec()),
                (leak(format!("/{tag}/{}", data_sync::UPDATE_APK_NAME)), apk),
                (leak(format!("/{tag}/{}", data_sync::UPDATE_APK_SUM_NAME)), sum.into_bytes()),
                (leak(format!("/{tag}/data/words.txt")), served.to_vec()),
            ],
            Mode::Ranges,
        );
        let root = humanity_core::test_temp::dir(name);
        std::fs::create_dir_all(root.path().join("data")).unwrap();
        std::fs::write(root.path().join("data/same.txt"), b"the same words").unwrap();
        std::fs::write(root.path().join("data/words.txt"), b"the words of v0.1600.1").unwrap();
        Route { server, root, tag }
    }

    fn job(&self, apk_size: u64) -> data_sync::PlanJob {
        let at = |name: &str| format!("{}/{}/{name}", self.server.base, self.tag);
        data_sync::PlanJob {
            tag: self.tag.into(),
            running: "0.1600.1".into(),
            vouch: data_sync::Vouch::UpdateApk { sum_url: at(data_sync::UPDATE_APK_SUM_NAME), size: apk_size },
            data_manifest_url: Some(at(&data_sync::data_manifest_name(self.tag))),
            update_apk_url: Some(at(data_sync::UPDATE_APK_NAME)),
            own_manifest_url: None,
            own_sig_url: None,
            root: self.root.path().to_path_buf(),
            skip_world: true,
            keys: humanity_protocol::release_signature::embedded_pubkeys(),
            whole_apk_size: 169_035_979,
        }
    }

    fn updates(&self) -> std::path::PathBuf {
        self.root.path().join("updates")
    }

    /// Plan, then download, as the phone's download thread does.
    fn run(&self, apk_size: u64) -> (data_sync::Plan, Result<(), phone::Refusal>) {
        let plan = data_sync::make_plan(&self.job(apk_size)).expect("planned").expect("a smaller update");
        let got = data_sync::download_with(&plan, self.tag, &self.updates(), &[&self.server.base], stand_in_inspect, &mut |_| true);
        (plan, got)
    }
}

const NEW_WORDS: &[u8] = b"the words of v0.1600.2";

fn release_files() -> Vec<DataFile> {
    vec![listed("data/same.txt", b"the same words"), listed("data/words.txt", NEW_WORDS)]
}

/// THE UPDATE APK'S ROUTE DOWNLOADS ONLY WHAT CHANGED, AND WAITS AS AN UPDATE: the update APK, then
/// the one file the data manifest inside it lists differently from the app's folder, checked, marked
/// ready for the release's program; the updates folder then holds an update waiting.
#[test]
fn the_update_apks_route_downloads_only_what_changed() {
    let manifest = manifest_json("v0.1600.2", &release_files());
    let r = Route::new("update_apk_route", phone::SAME_KEY, &manifest, &manifest, NEW_WORDS);
    let apk_size = stand_in_apk(phone::SAME_KEY, "0.1600.2", &manifest).len() as u64;
    let (plan, got) = r.run(apk_size);
    got.expect("the update APK's route");
    assert_eq!(plan.files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), vec!["data/words.txt"], "only the changed file is planned");
    assert_eq!(plan.bytes(), NEW_WORDS.len() as u64 + apk_size, "the download is the update APK and the changed file");
    let staging = data_sync::staging_dir(&r.updates(), r.tag);
    assert_eq!(std::fs::read(staging.join("files/data/words.txt")).ok().as_deref(), Some(NEW_WORDS), "the changed file was not staged");
    assert_eq!(data_sync::ready_of(&staging).map(|ready| ready.program), Some("0.1600.2".into()));
    assert_eq!(phone::waiting_in(&r.updates(), r.tag, "0.1600.1"), Some(phone::Waiting::Update));
}

/// A CHECK THAT FAILS LEAVES A DOWNLOAD WAITING FOR INSTALL (BUG-713): Check now on a phone with no
/// network, while a checked update waits, still shows Install, not only that the check went wrong.
///
/// Seen red 2026-12-23: "a failed check took Install away".
#[test]
fn a_failed_check_leaves_what_waits_for_install() {
    let v = "v0.1600.2";
    let mut u = phone_updater(v);
    u.android.waiting = |_| Some(phone::Waiting::Full);
    u.feed = || Err("no network".into());
    u.state = UpdateState::Ready { version: v.into() };
    u.check_now();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while u.state == UpdateState::Checking && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
        u.poll();
    }
    assert_eq!(u.state, UpdateState::Ready { version: v.into() }, "a failed check took Install away");
}

/// AN UPDATE APK WHOSE CERTIFICATE IS NOT THE INSTALLED APP'S IS REFUSED: deleted, nothing staged,
/// nothing waiting, and the refusal is the update APK's own (Try again takes the whole APK, which
/// Android checks against the installed app's certificate in turn). The phone's reading of the Java
/// answer refuses another certificate, another version and a missing manifest.
///
/// Seen red 2026-12-04 against a download that used the release's published data manifest when the
/// update APK's answer was not "same-key": "an update APK with another certificate was used: Ok(())".
#[test]
fn an_update_apk_with_another_certificate_is_refused() {
    let manifest = manifest_json("v0.1600.2", &release_files());
    let r = Route::new("update_apk_other_key", phone::OTHER_KEY, &manifest, &manifest, NEW_WORDS);
    let (_, got) = r.run(stand_in_apk(phone::OTHER_KEY, "0.1600.2", &manifest).len() as u64);
    assert!(matches!(got, Err(phone::Refusal::UpdateApkRefused(_))), "an update APK with another certificate was used: {got:?}");
    assert!(!r.updates().join(phone::update_file_name(r.tag)).exists(), "the refused update APK was kept");
    assert!(data_sync::ready_of(&data_sync::staging_dir(&r.updates(), r.tag)).is_none(), "files were staged on a refused update APK's word");
    assert_eq!(phone::waiting_in(&r.updates(), r.tag, "0.1600.1"), None);
    assert_eq!(phone::Refusal::UpdateApkRefused(String::new()).words_key(), phone::UPDATE_APK_REFUSED_KEY);

    let answer = |parts: &[&str]| phone::parse_inspect(&parts.iter().map(|p| p.to_string()).collect::<Vec<_>>(), "v0.1600.2");
    assert!(matches!(answer(&[phone::OTHER_KEY, "AB:CD"]), Err(phone::Refusal::UpdateApkRefused(_))));
    assert!(matches!(answer(&[phone::SAME_KEY, "0.1600.3", "{}"]), Err(phone::Refusal::UpdateApkRefused(_))), "an update APK of another version was read");
    assert!(matches!(answer(&[phone::SAME_KEY, "0.1600.2", ""]), Err(phone::Refusal::UpdateApkRefused(_))), "an update APK with no data manifest was read");
    assert!(matches!(answer(&["failed", "no such file"]), Err(phone::Refusal::UpdateApkRefused(_))));
    assert_eq!(answer(&[phone::SAME_KEY, "0.1600.2", "{}"]), Ok(b"{}".to_vec()));

    // The updater: Try again takes the whole APK this run.
    let v = "v0.1600.2";
    let mut u = phone_updater(v);
    u.state = UpdateState::Downloading { version: v.into(), progress: 0.5 };
    u.tx.send(UpdateMsg::Failed(phone::UPDATE_APK_REFUSED_KEY, "other key".into())).unwrap();
    u.poll();
    assert!(u.plan_job(v).is_none(), "a refused update APK's route was planned again");
}

/// A FILE NOT AS THE UPDATE APK'S DATA MANIFEST LISTS IS REFUSED, WHATEVER THE PUBLISHED COPY SAYS:
/// the release's published data manifest (vouched for by nothing) lists the bytes the server serves,
/// but the manifest inside the update APK lists the release's real ones: the file is refused, the
/// staging dropped, the update APK deleted, and nothing waits. A file not as either lists is refused too.
///
/// Seen red 2026-12-04 against a download that fetched the published manifest's files: "a file the
/// update APK's manifest does not list was staged: Ok(())".
#[test]
fn a_file_not_as_the_update_apks_manifest_lists_is_refused() {
    let tampered: &[u8] = b"words nobody released";
    let inside = manifest_json("v0.1600.2", &release_files());
    let published = manifest_json("v0.1600.2", &[listed("data/same.txt", b"the same words"), listed("data/words.txt", tampered)]);
    let r = Route::new("update_apk_tampered_file", phone::SAME_KEY, &inside, &published, tampered);
    let (_, got) = r.run(stand_in_apk(phone::SAME_KEY, "0.1600.2", &inside).len() as u64);
    assert!(matches!(got, Err(phone::Refusal::FileMismatch(_))), "a file the update APK's manifest does not list was staged: {got:?}");
    assert!(!data_sync::staging_dir(&r.updates(), r.tag).exists(), "the staging of a refused file was kept");
    assert!(!r.updates().join(phone::update_file_name(r.tag)).exists(), "the update APK of a refused download was kept");
    assert_eq!(phone::waiting_in(&r.updates(), r.tag, "0.1600.1"), None);

    let both = Route::new("update_apk_bad_file", phone::SAME_KEY, &inside, &inside, tampered);
    let (_, got) = both.run(stand_in_apk(phone::SAME_KEY, "0.1600.2", &inside).len() as u64);
    assert!(matches!(got, Err(phone::Refusal::FileMismatch(_))), "a file whose hash is not the listed one was staged: {got:?}");
}

static VETS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn vet_signed_now(_: &str, _: Option<&str>, _: Option<&str>) -> phone::Vetted {
    VETS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    phone::Vetted::Signed("5ab1".repeat(16).as_str().into())
}

/// "NO SIGNED MANIFEST" IS ASKED AGAIN ONCE THE RELEASE CARRIES ONE: the hourly release list shows the
/// release with its signed manifest now, so the release check runs again and its answer replaces the
/// first, the "installs by asking" line going with it; a list that still shows none leaves the answer
/// as it is (no check every hour for nothing), and a list without the version at hand is not taken.
///
/// Seen red 2026-12-04 against the run that kept its first answer: "the release check was not made
/// again: Done(\"v0.1600.3\", NoManifest)".
#[test]
fn no_signed_manifest_is_checked_again_once_the_release_carries_one() {
    let v = "v0.1600.3";
    let mut u = phone_updater(v);
    u.android.vet = vet_signed_now;
    u.release_check = ReleaseCheck::Done(v.into(), phone::Vetted::NoManifest);
    u.ask_this_time = Some(v.into());
    u.note = Some((v.into(), "app_update.offer_unverified", "this release carries no signed release manifest".into()));

    u.tx.send(UpdateMsg::Listed(vec![release(v, false)])).unwrap();
    u.poll();
    assert_eq!(u.release_check, ReleaseCheck::Done(v.into(), phone::Vetted::NoManifest), "a list with no signed manifest made the check again");
    assert_eq!(VETS.load(std::sync::atomic::Ordering::SeqCst), 0);

    u.tx.send(UpdateMsg::Listed(vec![release("v0.1600.9", true)])).unwrap();
    u.poll();
    assert!(u.available_releases.iter().any(|r| r.tag_name == v), "a list without the version at hand replaced the list");

    u.tx.send(UpdateMsg::Listed(vec![release(v, true)])).unwrap();
    u.poll();
    for _ in 0..50 {
        if matches!(u.release_check, ReleaseCheck::Done(_, phone::Vetted::Signed(_))) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        u.poll();
    }
    assert!(matches!(u.release_check, ReleaseCheck::Done(ref ver, phone::Vetted::Signed(_)) if ver == v), "the release check was not made again: {:?}", u.release_check);
    assert_eq!(VETS.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert!(u.note_shown().is_none(), "the first answer's line stayed: {:?}", u.note_shown());
    assert_ne!(u.ask_this_time.as_deref(), Some(v), "the first answer's install by asking stayed");
}

/// AN UPDATE APK CHECKED BY ITS CERTIFICATE IS HANDED OVER BY ASKING, NEVER BY ITSELF: the update APK
/// waits with no signed hash for it (it came by its certificate's route); Install streams it to Android
/// with no hash, so Android asks the person (and refuses it unless its certificate is the installed
/// app's). Until 2026-12-04 it was refused here, since only the signed route could have downloaded it.
///
/// Seen red 2026-12-04 against that refusal: "the update APK checked by its certificate was not handed
/// over: Ready { version: \"v0.1600.4\" }".
#[test]
fn an_update_apk_checked_by_its_certificate_is_handed_over_by_asking() {
    static HANDED: std::sync::Mutex<Vec<(String, bool, String)>> = std::sync::Mutex::new(Vec::new());
    fn stage(v: &str, by_itself: bool, sha: &str) -> Result<phone::Handoff, phone::Refusal> {
        HANDED.lock().unwrap().push((v.to_string(), by_itself, sha.to_string()));
        Ok(phone::Handoff::Staged)
    }
    let v = "v0.1600.4";
    let mut u = phone_updater(v);
    u.install_mode = InstallMode::ByItself;
    u.android.stage = stage;
    u.android.waiting = |_| Some(phone::Waiting::Update);
    u.hold_gate = |_| hold::Read::NoHold;
    u.state = UpdateState::Ready { version: v.into() };
    // A signed manifest that lists only the whole APK: no hash for the update APK.
    u.release_check = ReleaseCheck::Done(v.into(), phone::Vetted::Signed("5ab1".repeat(16).as_str().into()));
    assert!(!u.installs_without_asking(v), "an update APK with no signed hash would install by itself");
    u.install_downloaded();
    assert!(u.handing, "the update APK checked by its certificate was not handed over: {:?}", u.state);
    for _ in 0..50 {
        if !HANDED.lock().unwrap().is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(HANDED.lock().unwrap().as_slice(), &[(v.to_string(), false, String::new())], "handed over other than by asking with no hash");
}

/// THE LINE SAYS WHAT THE DOWNLOAD REALLY IS, AND WHY WHEN IT IS THE WHOLE APP: "up to" the whole APK
/// before the download plans the smaller update; the plain size and a reason when it takes the whole
/// APK (no smaller download on the release, too much changed, the plan could not be made, a part refused).
///
/// Seen red 2026-12-04 against the line before: "the offer named the whole APK as what downloads".
#[test]
fn the_line_says_up_to_and_why_the_whole_app() {
    use crate::gui::bottom_strip::update_offer::{detail, sentence};
    use humanity_core::i18n::t;
    let v = "v0.1600.5";
    let mut u = phone_updater(v);
    let words = sentence(&u);
    assert!(words.contains("up to 161.2 MB"), "the offer named the whole APK as what downloads: {words}");
    assert_eq!(detail(&u), None);

    u.whole_why = Some((v.into(), "app_update.whole_most_changed"));
    assert!(!sentence(&u).contains("up to"));
    assert_eq!(detail(&u), Some(t("app_update.whole_most_changed")));
    u.whole_why = Some((v.into(), "app_update.whole_unplanned"));
    assert_eq!(detail(&u), Some(t("app_update.whole_unplanned")));
    u.whole_why = None;

    u.smaller_refused = Some(v.into());
    assert_eq!(detail(&u), Some(t("app_update.whole_refused")));
    u.smaller_refused = None;

    u.available_releases[0].assets.retain(|a| a.name != data_sync::data_manifest_name(v));
    assert!(!sentence(&u).contains("up to"), "a release with no smaller download said up to");
    assert_eq!(detail(&u), Some(t("app_update.whole_no_parts")));
    u.state = UpdateState::Downloading { version: v.into(), progress: 0.1 };
    assert_eq!(detail(&u), Some(t("app_update.whole_no_parts")), "the downloading line does not say why the whole app");

    // A desktop says neither.
    u.target = UpdateTarget::Desktop;
    assert_eq!(detail(&u), None);
}
