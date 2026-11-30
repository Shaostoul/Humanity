//! Smaller updates through the updater and the phone's folder (2026-11-28; data_sync.rs holds the
//! file sync's own tests): what the signed manifest vouches for, the plan, the download into the
//! updates folder, what waits there, and what the line and Install do with it.

use super::*;
use crate::updater::data_sync::{self, DataFile, Plan, Ready};
use crate::updater::test_server::{sample, serve, sha256_hex, Mode};
use humanity_protocol::release_signature::{ManifestSignature, SigningPubkeys, HYBRID_ALG};

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Test keys and a signer over them (the protocol's own tests sign the same way).
fn keys() -> (SigningPubkeys, impl Fn(&[u8]) -> Vec<u8>) {
    use base64::Engine;
    let ed = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
    let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&[9u8; 32]);
    let pubs = SigningPubkeys { ed25519: hex::encode(ed.verifying_key().as_bytes()), dilithium: hex::encode(dil.public_key()) };
    let sign = move |bytes: &[u8]| {
        let b64 = base64::engine::general_purpose::STANDARD;
        let sig = ManifestSignature { alg: HYBRID_ALG.into(), ed25519: b64.encode(ed25519_dalek::Signer::sign(&ed, bytes).to_bytes()), dilithium: b64.encode(dil.sign(bytes)) };
        serde_json::to_vec(&sig).unwrap()
    };
    (pubs, sign)
}

fn listed(path: &str, bytes: &[u8]) -> DataFile {
    DataFile { path: path.into(), size: bytes.len() as u64, sha256: sha256_hex(bytes), world: false, compiled_in: false }
}

/// THE SIGNED MANIFEST VOUCHES FOR THE SMALLER UPDATE'S PARTS: a manifest listing the update APK and
/// the release's data manifest, and carrying the program fingerprint, hands all three on with the
/// APK's hash; one that lists only the APK hands on the APK's hash alone (the whole APK then).
///
/// Seen red 2026-11-28 with vet_with filling only the APK's hash: "the update APK the signed manifest
/// lists was not handed on: None".
#[test]
fn the_signed_manifest_vouches_for_the_smaller_updates_parts() {
    let (pubs, sign) = keys();
    let (apk, update, dm) = (sha256_hex(b"apk"), sha256_hex(b"update"), sha256_hex(b"data manifest"));
    let manifest = format!(
        r#"{{"version":"0.1580.0","program":"abc123","artifacts":[{{"name":"{}","sha256":"{apk}","size":3}},{{"name":"{}","sha256":"{update}","size":6}},{{"name":"data-manifest-v0.1580.0.json","sha256":"{dm}","size":13}}]}}"#,
        phone::APK_NAME,
        data_sync::UPDATE_APK_NAME
    )
    .into_bytes();
    match phone::vet_with(&manifest, &sign(&manifest), "v0.1580.0", &pubs) {
        phone::Vetted::Signed(s) => {
            assert_eq!(s.apk, apk);
            assert_eq!(s.update_apk, Some((update, 6)), "the update APK the signed manifest lists was not handed on: {:?}", s.update_apk);
            assert_eq!(s.data_manifest, Some(("data-manifest-v0.1580.0.json".into(), dm, 13)));
            assert_eq!(s.program.as_deref(), Some("abc123"));
        }
        other => panic!("a signed manifest listing the smaller update's parts: {other:?}"),
    }
    let apk_only = format!(r#"{{"version":"0.1580.0","artifacts":[{{"name":"{}","sha256":"{apk}","size":3}}]}}"#, phone::APK_NAME).into_bytes();
    assert_eq!(phone::vet_with(&apk_only, &sign(&apk_only), "v0.1580.0", &pubs), phone::Vetted::Signed(apk.as_str().into()));
}

/// THE PLAN FETCHES ONLY WHAT CHANGED, THEN THE PROGRAM ALONE, OR NO PROGRAM FOR A RELEASE OF FILES
/// ONLY: against the app's folder, the plan lists the files that differ; its program is the release's
/// when the release's program fingerprint differs from the running version's (both signed), and none
/// (the files are for the running program) when they are equal. A data manifest the signed manifest
/// does not vouch for is not used.
///
/// Seen red 2026-11-28 with the program comparison left out of make_plan: "a release whose program is
/// the running one still planned the update APK".
#[test]
fn the_plan_fetches_only_what_changed_then_the_program_alone() {
    let (pubs, sign) = keys();
    let (same, changed_new) = (sample(1000), b"the words of v0.1581.0".to_vec());
    let data = format!(
        r#"{{"version":"v0.1581.0","files":[{},{}]}}"#,
        serde_json::to_string(&listed("data/same.bin", &same)).unwrap(),
        serde_json::to_string(&listed("data/words.txt", &changed_new)).unwrap()
    )
    .into_bytes();
    let own = |program: &str| format!(r#"{{"version":"0.1580.0","program":"{program}","artifacts":[]}}"#).into_bytes();
    let (own_same, own_other) = (own("p1"), own("p0"));
    let server = serve(
        vec![
            ("/v0.1581.0/data-manifest-v0.1581.0.json", data.clone()),
            ("/own-same/release-manifest.json", own_same.clone()),
            ("/own-same/release-manifest.json.sig.json", sign(&own_same)),
            ("/own-other/release-manifest.json", own_other.clone()),
            ("/own-other/release-manifest.json.sig.json", sign(&own_other)),
        ],
        Mode::Ranges,
    );
    let dir = humanity_core::test_temp::dir("smaller_plan");
    std::fs::create_dir_all(dir.path().join("data")).unwrap();
    std::fs::write(dir.path().join("data/same.bin"), &same).unwrap();
    std::fs::write(dir.path().join("data/words.txt"), b"the words of v0.1580.0").unwrap();
    let job = |own_dir: &str, data_sha: &str| data_sync::PlanJob {
        tag: "v0.1581.0".into(),
        running: "0.1580.0".into(),
        signed: phone::Signed {
            apk: "aa".into(),
            update_apk: Some(("bb".repeat(32), 43_000_000)),
            data_manifest: Some(("data-manifest-v0.1581.0.json".into(), data_sha.into(), data.len() as u64)),
            program: Some("p1".into()),
            notes: None,
        },
        data_manifest_url: Some(format!("{}/v0.1581.0/data-manifest-v0.1581.0.json", server.base)),
        update_apk_url: Some(format!("{}/v0.1581.0/{}", server.base, data_sync::UPDATE_APK_NAME)),
        own_manifest_url: Some(format!("{}/{own_dir}/release-manifest.json", server.base)),
        own_sig_url: Some(format!("{}/{own_dir}/release-manifest.json.sig.json", server.base)),
        root: dir.path().to_path_buf(),
        skip_world: true,
        keys: pubs.clone(),
        whole_apk_size: 169_035_979,
    };
    let program = data_sync::make_plan(&job("own-other", &sha256_hex(&data))).expect("planned").expect("the release offers a smaller update");
    assert_eq!(program.files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), vec!["data/words.txt"], "only the changed file is fetched");
    assert_eq!(program.apk.as_ref().map(|a| a.size), Some(43_000_000), "a release with another program brings the program alone");
    assert_eq!(program.program, "0.1581.0");
    assert_eq!(program.bytes(), changed_new.len() as u64 + 43_000_000);
    let files_only = data_sync::make_plan(&job("own-same", &sha256_hex(&data))).expect("planned").expect("smaller");
    assert!(files_only.apk.is_none(), "a release whose program is the running one still planned the update APK");
    assert_eq!(files_only.program, "0.1580.0", "a release of files only is for the running program");
    assert!(data_sync::make_plan(&job("own-other", &sha256_hex(b"another"))).is_err(), "a data manifest the signed manifest does not vouch for was used");
    let mut no_parts = job("own-other", &sha256_hex(&data));
    no_parts.signed.update_apk = None;
    assert_eq!(data_sync::make_plan(&no_parts), Ok(None), "a release without the update APK in its signed manifest offers no smaller update");
    // Nearly the whole APK anyway (the critic, 2026-11-29): the whole APK, one file from the
    // release-asset host. Seen red with the threshold left out: "a smaller update as large as the whole
    // APK was planned". A release of files only keeps its files (the whole APK would mean an install).
    let mut nearly_whole = job("own-other", &sha256_hex(&data));
    nearly_whole.whole_apk_size = 50_000_000;
    assert_eq!(data_sync::make_plan(&nearly_whole), Ok(None), "a smaller update as large as the whole APK was planned");
    let mut files_only_large = job("own-same", &sha256_hex(&data));
    files_only_large.whole_apk_size = 10;
    assert!(data_sync::make_plan(&files_only_large).is_ok_and(|p| p.is_some()), "a release of files only fell back to an install");
}

/// THE SMALLER DOWNLOAD STAGES THE FILES, THEN THE PROGRAM ALONE, AND WHAT WAITS SAYS SO: the changed
/// files land in the release's staging folder, marked ready for the release's program, the update APK
/// beside the updates (checked against the signed hash), and the updates folder then holds an update
/// waiting (the update APK with its files). An update APK whose bytes are not the signed ones is
/// refused. A release of files only, ready for the running program, waits as files only.
///
/// Seen red 2026-11-28 with waiting_in not asking for the staged files: "an update APK whose files
/// were not all fetched was offered to install: Some(Update)".
#[test]
fn the_smaller_download_stages_the_files_then_the_program_alone() {
    let (words, apk) = (b"the words of v0.1581.0".to_vec(), sample(70_000));
    let tag = "v0.1581.0";
    let server = serve(vec![(leak(format!("/{tag}/data/words.txt")), words.clone()), ("/update.apk", apk.clone())], Mode::Ranges);
    let dir = humanity_core::test_temp::dir("smaller_download");
    let updates = dir.path().join("updates");
    std::fs::create_dir_all(&updates).unwrap();
    let plan = |sha: String| Plan {
        files: vec![listed("data/words.txt", &words)],
        file_bytes: words.len() as u64,
        apk: Some(data_sync::ApkPart { url: format!("{}/update.apk", server.base), sha256: sha, size: apk.len() as u64 }),
        program: "0.1581.0".into(),
    };
    // A plain update APK file, with no staged files beside it, is not an update waiting.
    std::fs::write(updates.join(phone::update_file_name(tag)), b"stray").unwrap();
    assert_eq!(phone::waiting_in(&updates, tag, "0.1580.0"), None, "an update APK whose files were not all fetched was offered to install");
    std::fs::remove_file(updates.join(phone::update_file_name(tag))).unwrap();

    let bad = data_sync::download_with(&plan(sha256_hex(b"other")), tag, &updates, &[&server.base], &mut |_| true);
    // Refused as a file of the smaller update, so Try again takes the whole APK (seen red 2026-11-29
    // against the NotSigned refusal of the first version, which Try again answered with the same
    // smaller route: "an update APK that is not the signed one was kept: Err(NotSigned(...))").
    assert!(matches!(bad, Err(phone::Refusal::FileMismatch(_))), "an update APK that is not the signed one was kept: {bad:?}");
    assert!(!updates.join(phone::update_file_name(tag)).exists());

    let mut last = 0.0f32;
    data_sync::download_with(&plan(sha256_hex(&apk)), tag, &updates, &[&server.base], &mut |p| {
        last = p;
        true
    })
    .expect("the smaller download");
    assert!((last - 1.0).abs() < 1e-3, "the progress covers the files and the program: {last}");
    assert_eq!(std::fs::read(updates.join(phone::update_file_name(tag))).unwrap(), apk);
    assert_eq!(data_sync::ready_of(&data_sync::staging_dir(&updates, tag)).map(|r| r.program), Some("0.1581.0".into()));
    assert_eq!(phone::waiting_in(&updates, tag, "0.1580.0"), Some(phone::Waiting::Update));

    let files_only_tag = "v0.1582.0";
    let staging = data_sync::staging_dir(&updates, files_only_tag);
    std::fs::create_dir_all(&staging).unwrap();
    std::fs::write(staging.join(data_sync::READY_NAME), serde_json::to_vec(&Ready { version: "0.1582.0".into(), program: "0.1580.0".into(), files: vec![], keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
    assert_eq!(phone::waiting_in(&updates, files_only_tag, "0.1580.0"), Some(phone::Waiting::FilesOnly));
    assert_eq!(phone::waiting_in(&updates, files_only_tag, "0.1581.0"), None, "files for another program are not waiting for this one");
}

fn waits_update(_: &str) -> Option<phone::Waiting> {
    Some(phone::Waiting::Update)
}

fn waits_files_only(_: &str) -> Option<phone::Waiting> {
    Some(phone::Waiting::FilesOnly)
}

const UPDATE_SHA: &str = "0bd0bd0bd0bd0bd0bd0bd0bd0bd0bd0bd0bd0bd0bd0bd0bd0bd0bd0bd0bd0bd0b";

/// WHAT WAITS DECIDES WHAT ANDROID IS HANDED, AND A RELEASE OF FILES ONLY INSTALLS NOTHING: with the
/// update APK waiting, Android is told to take only the update APK's signed hash (not the whole
/// APK's); with a release of files only waiting, Install hands Android nothing, the line says its
/// files are used from the next start, and it has no Install button's work to do.
///
/// Seen red 2026-11-28 with signed_hash naming the whole APK's hash whatever waited: "the update APK
/// was handed with the whole APK's hash".
#[test]
fn what_waits_decides_what_android_is_handed() {
    let v = "v0.1596.0";
    let signed = phone::Signed { apk: "5ab1".repeat(16), update_apk: Some((UPDATE_SHA.into(), 43)), ..Default::default() };
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Phone;
    u.feed = no_releases_here;
    u.android = test_android_here();
    u.android.waiting = waits_update;
    u.state = UpdateState::Ready { version: v.into() };
    u.release_check = ReleaseCheck::Done(v.into(), phone::Vetted::Signed(signed.clone()));
    assert_eq!(u.signed_hash(v), Some(UPDATE_SHA), "the update APK was handed with the whole APK's hash");
    u.android.waiting = |_| Some(phone::Waiting::Full);
    assert_eq!(u.signed_hash(v), Some(signed.apk.as_str()));

    u.android.waiting = waits_files_only;
    assert!(u.waiting_files_only());
    u.install_downloaded();
    assert!(!u.handing && u.install_when_checked.is_none(), "a release of files only was handed to Android");
    let words = crate::gui::bottom_strip::update_offer::sentence(&u);
    assert!(words.contains("next time it starts") && words.contains(v), "the line does not say the files are used from the next start: {words}");
}

/// THE OFFER NAMES WHAT THE DOWNLOAD REALLY IS: the smaller update's bytes, saying only what changed,
/// once it is planned; the whole APK's before, and for a release that offers no smaller update. A
/// refused smaller update (a file that was not the signed one) downloads the whole APK next.
///
/// Seen red 2026-11-28 with the line naming the asset's size whatever the plan: "the offer named
/// 161.2 MB, not the smaller update's size".
#[test]
fn the_offer_names_what_the_download_really_is() {
    let v = "v0.1596.1";
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Phone;
    u.state = UpdateState::Available { version: v.into(), download_url: String::new(), release_notes: String::new(), asset_size: 169_035_979 };
    assert_eq!(u.offer_size(), 169_035_979);
    u.plan = PlanState::Done(v.into(), Some(Plan { files: vec![], file_bytes: 2_000_000, apk: Some(data_sync::ApkPart { url: String::new(), sha256: String::new(), size: 43_000_000 }), program: "0.1596.1".into() }));
    assert_eq!(u.offer_size(), 45_000_000);
    let words = crate::gui::bottom_strip::update_offer::sentence(&u);
    assert!(words.contains("42.9 MB") && words.contains("only what changed"), "the offer named 161.2 MB, not the smaller update's size: {words}");
    u.smaller_refused = Some(v.into());
    assert_eq!(u.offer_size(), 169_035_979, "a refused smaller update still offered itself");
}

/// A phone release carrying the whole APK and its checksum, the update APK and the data manifest.
fn parts_release(tag: &str) -> ReleaseInfo {
    let asset = |name: &str, size: u64| ReleaseAsset { name: name.into(), browser_download_url: format!("https://example.invalid/{tag}/{name}"), size };
    ReleaseInfo {
        tag_name: tag.into(),
        name: tag.into(),
        body: String::new(),
        published_at: String::new(),
        assets: vec![
            asset(phone::APK_NAME, 169_035_979),
            asset(phone::APK_SUM_NAME, 95),
            asset(data_sync::UPDATE_APK_NAME, 43_000_000),
            asset(&format!("data-manifest-{tag}.json"), 1_000_000),
        ],
        prerelease: false,
        draft: false,
    }
}

fn signed_parts(tag: &str) -> phone::Signed {
    phone::Signed {
        apk: "5ab1".repeat(16),
        update_apk: Some((UPDATE_SHA.into(), 43_000_000)),
        data_manifest: Some((format!("data-manifest-{tag}.json"), "d0".repeat(32), 1_000_000)),
        program: None,
        notes: None,
    }
}

/// A RELEASE WHOSE SIGNED MANIFEST LISTS NO SMALLER UPDATE HAS NOTHING TO PLAN: the whole APK, as
/// before; one that lists both parts, and carries them, has a plan to make.
#[test]
fn a_release_without_the_parts_is_the_whole_apk() {
    let v = "v0.1596.2";
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Phone;
    u.available_releases = vec![parts_release(v)];
    u.release_check = ReleaseCheck::Done(v.into(), phone::Vetted::Signed("aa".into()));
    assert!(u.plan_job(v).is_none(), "a release whose signed manifest lists no parts was planned");
    u.release_check = ReleaseCheck::Done(v.into(), phone::Vetted::Signed(signed_parts(v)));
    let job = u.plan_job(v).expect("a release with both parts is planned");
    assert_eq!(job.whole_apk_size, 169_035_979);
    u.smaller_refused = Some(v.into());
    assert!(u.plan_job(v).is_none(), "a refused smaller route was planned again");
}

static PLANS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn counting_plan(_: &data_sync::PlanJob) -> Result<Option<Plan>, String> {
    PLANS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    Ok(None)
}

/// NOTHING IS PLANNED WHEN NOTHING IS GOING TO DOWNLOAD (2026-11-29, the critic): on mobile data with
/// mobile data not allowed, an install by itself offers the update and waits for Wi-Fi, and fetches no
/// data manifest and hashes no file meanwhile; the plan is made on the download's own thread.
///
/// Seen red 2026-11-29 with the plan started before the network check again: "a plan was made on
/// mobile data that was not going to download: 1".
#[test]
fn nothing_is_planned_when_nothing_is_going_to_download() {
    let v = "v0.1596.3";
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Phone;
    u.feed = no_releases_here;
    u.android = test_android_here();
    u.android.metered = || true;
    u.android.plan = counting_plan;
    u.available_releases = vec![parts_release(v)];
    u.evaluate_update();
    u.release_check = ReleaseCheck::Done(v.into(), phone::Vetted::Signed(signed_parts(v)));
    u.poll();
    std::thread::sleep(std::time::Duration::from_millis(200));
    u.poll();
    assert_eq!(PLANS.load(std::sync::atomic::Ordering::SeqCst), 0, "a plan was made on mobile data that was not going to download: {}", PLANS.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.offer_metered"));
}

/// AN UPDATE APK WITHOUT ITS SIGNED HASH IS REFUSED, NEVER HANDED OVER UNCHECKED (2026-11-29, the
/// critic): the update APK waits, but this run's signed record does not list it; Install deletes it and
/// says the version is not the one signed for release, instead of handing it to Android with no hash.
///
/// Seen red 2026-11-29 against the hand-off that sent an empty hash: "an update APK with no signed hash
/// was handed to Android".
#[test]
fn an_update_apk_without_its_signed_hash_is_refused() {
    let v = "v0.1596.4";
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Phone;
    u.feed = no_releases_here;
    u.android = test_android_here();
    u.android.waiting = waits_update;
    u.state = UpdateState::Ready { version: v.into() };
    u.release_check = ReleaseCheck::Done(v.into(), phone::Vetted::Signed("5ab1".repeat(16).as_str().into()));
    u.install_downloaded();
    assert!(!u.handing, "an update APK with no signed hash was handed to Android");
    assert!(matches!(&u.state, UpdateState::Failed { key: "app_update.not_signed_release", .. }), "{:?}", u.state);
}

/// A SMALLER ROUTE THAT CANNOT BE FETCHED FALLS BACK TO THE WHOLE APK (2026-11-29, the critic: a
/// network that refuses GitHub's raw file host, a school's or a country's filter, never updated, and
/// asked every minute): the changed files' host refuses the connection, so the download takes the whole
/// APK from the release-asset host at once, checked against its checksum, and says it fell back.
///
/// Seen red 2026-11-29 with the fall-back left out: "the smaller route's failure stopped the update:
/// [Failed(...)]".
#[test]
fn a_smaller_route_that_cannot_be_fetched_falls_back_to_the_whole_apk() {
    let apk = sample(80_000);
    let sum = format!("{}  {}\n", sha256_hex(&apk), phone::APK_NAME);
    let server = serve(vec![("/apk", apk.clone()), ("/apk.sha256", sum.into_bytes())], Mode::Ranges);
    // A source nothing listens on: the raw host refused.
    let refused = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let a = l.local_addr().unwrap();
        drop(l);
        format!("http://{a}")
    };
    let dir = humanity_core::test_temp::dir("smaller_fallback");
    let (tx, rx) = std::sync::mpsc::channel();
    let reply = Reply { tx, waker: Waker::default() };
    let d = PhoneDownload {
        ver: "v0.1596.5".into(),
        apk_urls: vec![format!("{}/apk", server.base)],
        sum_url: format!("{}/apk.sha256", server.base),
        whole_size: apk.len() as u64,
        folder: dir.path().to_path_buf(),
        planned: Some(Plan { files: vec![listed("data/a.txt", b"new words")], file_bytes: 9, apk: Some(data_sync::ApkPart { url: refused.clone(), sha256: UPDATE_SHA.into(), size: 10 }), program: "0.1596.5".into() }),
        job: None,
        sources: vec![refused],
        plan_fn: counting_plan,
        gate_fn: |_| hold::Read::NoHold,
        metered: || false,
        watch_network: false,
        charging: None,
        notes: NotesJob::default(),
        notes_sha: None,
    };
    phone_download(d, &reply);
    let msgs: Vec<String> = rx.try_iter().filter(|m| !matches!(m, UpdateMsg::DownloadProgress(_))).map(|m| match m {
        UpdateMsg::SmallerFailed(..) => "SmallerFailed".to_string(),
        UpdateMsg::Applied(v) => format!("Applied({v})"),
        UpdateMsg::Failed(k, d) => format!("Failed({k}: {d})"),
        _ => "other".to_string(),
    }).collect();
    assert_eq!(msgs, vec!["SmallerFailed".to_string(), "Applied(v0.1596.5)".to_string()], "the smaller route's failure stopped the update: {msgs:?}");
    assert_eq!(std::fs::read(dir.path().join(phone::file_name("v0.1596.5"))).unwrap(), apk, "the whole APK, checked, waits");
}

/// An address nothing listens on (a refused connection).
fn refused_base() -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let a = l.local_addr().unwrap();
    drop(l);
    format!("http://{a}")
}

/// Run a phone download and say what it answered (progress left out).
fn answers(d: PhoneDownload) -> Vec<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let reply = Reply { tx, waker: Waker::default() };
    phone_download(d, &reply);
    rx.try_iter()
        .filter(|m| !matches!(m, UpdateMsg::DownloadProgress(_)))
        .map(|m| match m {
            UpdateMsg::SmallerFailed(..) => "SmallerFailed".to_string(),
            UpdateMsg::Applied(v) => format!("Applied({v})"),
            UpdateMsg::Withdrawn(v) => format!("Withdrawn({v})"),
            UpdateMsg::Failed(k, _) => format!("Failed({k})"),
            UpdateMsg::Holds(_) => "Holds".to_string(),
            _ => "other".to_string(),
        })
        .collect()
}

/// A NETWORK DROP IS RETRIED, NOT SENT TO THE WHOLE APK (2026-11-29, the critic's second look: a Wi-Fi
/// drop during the smaller download fell back at once, the whole APK's checksum then failed as "no
/// checksum", nothing retried, and Try again took the whole 169 MB): with both hosts unreachable the
/// download answers a plain download failure (which a download by itself retries with its backoff, the
/// parts kept), and does not fall back.
///
/// Seen red 2026-11-29 against the fall-back that did not ask whether the release-asset host answered:
/// "a network drop fell back to the whole APK: [\"SmallerFailed\", \"Failed(app_update.no_checksum)\"]".
#[test]
fn a_network_drop_is_retried_not_sent_to_the_whole_apk() {
    let down = refused_base();
    let dir = humanity_core::test_temp::dir("smaller_drop");
    let got = answers(PhoneDownload {
        ver: "v0.1596.7".into(),
        apk_urls: vec![format!("{down}/apk")],
        sum_url: format!("{down}/apk.sha256"),
        whole_size: 80_000,
        folder: dir.path().to_path_buf(),
        planned: Some(Plan { files: vec![listed("data/a.txt", b"new words")], file_bytes: 9, apk: Some(data_sync::ApkPart { url: down.clone(), sha256: UPDATE_SHA.into(), size: 10 }), program: "0.1596.7".into() }),
        job: None,
        sources: vec![down.clone()],
        plan_fn: counting_plan,
        gate_fn: |_| hold::Read::NoHold,
        metered: || false,
        watch_network: false,
        charging: None,
        notes: NotesJob::default(),
        notes_sha: None,
    });
    assert_eq!(got, vec!["Failed(app_update.failed_download)".to_string()], "a network drop fell back to the whole APK: {got:?}");
}

/// A RELEASE OF FILES ONLY IS MARKED AS READ FOR ITS HOLD ONCE ITS FILES ARE IN, OR WITHDRAWN WHEN HELD
/// (2026-11-29, the critic's second look): the next start moves it in only with that fresh mark.
///
/// Seen red 2026-11-29 against the download that wrote no mark: "no fresh mark of a hold read beside
/// the files".
#[test]
fn a_release_of_files_only_is_marked_as_read_for_its_hold() {
    let words = b"new words".to_vec();
    let tag = "v0.1596.8";
    let server = serve(vec![(leak(format!("/{tag}/data/a.txt")), words.clone())], Mode::Ranges);
    let run = |gate: HoldGate, dir: &humanity_core::test_temp::TempPath| {
        answers(PhoneDownload {
            ver: tag.into(),
            apk_urls: vec![String::new()],
            sum_url: String::new(),
            whole_size: 1,
            folder: dir.path().to_path_buf(),
            planned: Some(Plan { files: vec![listed("data/a.txt", &words)], file_bytes: words.len() as u64, apk: None, program: "0.1578.0".into() }),
            job: None,
            sources: vec![server.base.clone()],
            plan_fn: counting_plan,
            gate_fn: gate,
            metered: || false,
            watch_network: false,
            charging: None,
            notes: NotesJob::default(),
            notes_sha: None,
        })
    };
    let dir = humanity_core::test_temp::dir("smaller_files_only_mark");
    assert_eq!(run(|_| hold::Read::NoHold, &dir), vec![format!("Applied({tag})")]);
    assert!(data_sync::gated_fresh(&data_sync::staging_dir(dir.path(), tag), tag, data_sync::now_secs()), "no fresh mark of a hold read beside the files");
    let held_dir = humanity_core::test_temp::dir("smaller_files_only_held");
    let got = run(
        |v| {
            // The gate at the download's start lets it through; the one after the files are in finds it held.
            static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            if CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst) % 2 == 0 {
                hold::Read::NoHold
            } else {
                hold::Read::Checked(humanity_protocol::release_hold::ReleaseHold::new(v, true, "", 1))
            }
        },
        &held_dir,
    );
    assert_eq!(got, vec!["Holds".to_string(), format!("Withdrawn({tag})")], "a release held after its files arrived was applied: {got:?}");
}

/// A DOWNLOAD BY ITSELF THAT KEEPS FAILING WAITS LONGER EACH TIME (2026-11-29, the critic: a network
/// that could never reach the host was asked every minute, for ever): a minute, then two, then four,
/// up to an hour.
///
/// Seen red 2026-11-29 with the wait fixed at a minute: "the second failure in a row waited 60 s
/// again".
#[test]
fn a_download_by_itself_that_keeps_failing_waits_longer_each_time() {
    let v = "v0.1596.6";
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Phone;
    u.feed = no_releases_here;
    u.android = test_android_here();
    u.available_releases = vec![parts_release(v)];
    let mut waits = Vec::new();
    for _ in 0..3 {
        u.state = UpdateState::Downloading { version: v.into(), progress: 0.1 };
        u.downloading_by_itself = true;
        u.tx.send(UpdateMsg::Failed("app_update.failed_download", "connection refused".into())).unwrap();
        let before = std::time::Instant::now();
        u.poll();
        waits.push(u.next_network_check.map_or(0, |t| t.duration_since(before).as_secs()));
    }
    assert!(waits[0] >= 55 && waits[0] <= 61, "the first wait: {waits:?}");
    assert!(waits[1] >= 115, "the second failure in a row waited {} s again", waits[1]);
    assert!(waits[2] >= 235, "the third: {waits:?}");
}

fn no_releases_here() -> Result<Vec<ReleaseInfo>, String> {
    Ok(Vec::new())
}

fn test_android_here() -> phone::Android {
    fn stage(_: &str, _: bool, _: &str) -> Result<phone::Handoff, phone::Refusal> {
        Ok(phone::Handoff::Staged)
    }
    phone::Android {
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
    }
}
