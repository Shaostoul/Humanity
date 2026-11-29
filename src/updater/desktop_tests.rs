//! The desktop's update: the files that changed come with the program, staged and moved in at the next
//! start (BUG-430), and Install by itself, never in a developer's build.

use super::*;
use crate::updater::*;
use crate::updater::test_server::{serve, sha256_hex, Mode};

fn listed(path: &str, bytes: &[u8]) -> DataFile {
    DataFile { path: path.into(), size: bytes.len() as u64, sha256: sha256_hex(bytes), world: false, compiled_in: false }
}

fn manifest(version: &str, files: Vec<DataFile>) -> DataManifest {
    DataManifest { version: version.into(), files }
}

/// THE DESKTOP FETCHES WHAT CHANGED BETWEEN THE RELEASES, NOTHING ELSE: a file changed between them is
/// fetched where the folder holds it; a file new in the release is fetched; a file unchanged between them
/// is left alone even when the person edited it; a file the folder never held and the running release had
/// is not filled in; the compiled-in files are the program's; the 3D world's files are the desktop's.
/// Without the running release's manifest, only the files the folder holds that differ.
///
/// Seen red 2026-11-29 with plan fetching every file the folder lacks or holds differently: "an update
/// filled in a file this install never held: [\"assets/models/never_installed.glb\"]".
#[test]
fn the_desktop_fetches_what_changed_between_the_releases() {
    let root = humanity_core::test_temp::dir("desktop_plan");
    let write = |rel: &str, bytes: &[u8]| {
        let p = root.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
    };
    write("data/changed.json", b"old words");
    write("data/edited.json", b"the person's own words");
    write("assets/world/tree.glb", b"old tree");
    write("data/same.json", b"same");
    let mut world = listed("assets/world/tree.glb", b"new tree");
    world.world = true;
    let mut compiled = listed("data/items.csv", b"new items");
    compiled.compiled_in = true;
    let new = manifest(
        "0.1600.8",
        vec![listed("data/changed.json", b"new words"), listed("data/edited.json", b"shipped words"), listed("data/brand_new.json", b"hello"), listed("assets/models/never_installed.glb", b"glb v2"), listed("data/same.json", b"same"), world, compiled],
    );
    let own = manifest(
        "0.1600.7",
        vec![listed("data/changed.json", b"old words"), listed("data/edited.json", b"shipped words"), listed("assets/models/never_installed.glb", b"glb v1"), listed("data/same.json", b"same"), listed("assets/world/tree.glb", b"old tree")],
    );
    let got: Vec<String> = plan(&new, Some(&own), root.path()).files.into_iter().map(|f| f.path).collect();
    assert_eq!(got, vec!["data/changed.json", "data/brand_new.json", "assets/world/tree.glb"], "an update filled in a file this install never held, or touched one that did not change: {got:?}");
    let got: Vec<String> = plan(&new, None, root.path()).files.into_iter().map(|f| f.path).collect();
    assert_eq!(got, vec!["data/changed.json", "data/edited.json", "assets/world/tree.glb"], "without the running release's manifest only the files held that differ: {got:?}");
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Test keys and a signer over them (the protocol's own tests sign the same way).
fn keys() -> (humanity_protocol::release_signature::SigningPubkeys, impl Fn(&[u8]) -> Vec<u8>) {
    use base64::Engine;
    use humanity_protocol::release_signature::{ManifestSignature, SigningPubkeys, HYBRID_ALG};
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

/// A RELEASE'S FILES ARE STAGED FOR ITS PROGRAM AND MOVED IN AT THE NEXT START: the release's data
/// manifest (its hash in the release's signed manifest) and the running release's (signed by its own
/// manifest) are read from the release, the changed file is fetched and checked into the staging
/// folder marked ready for the release's program, and the start of that program moves it into the
/// folder, all or nothing.
///
/// Seen red 2026-11-29 with sync staging the files for the running program: "the staged files are
/// marked for the running program, so the new one never moves them in".
#[test]
fn a_releases_files_are_staged_for_its_program_and_moved_in_at_the_next_start() {
    let (pubs, sign) = keys();
    let new_words = b"new words".to_vec();
    let new_dm = format!(r#"{{"version":"0.1600.9","files":[{{"path":"data/a.json","size":{},"sha256":"{}"}}]}}"#, new_words.len(), sha256_hex(&new_words)).into_bytes();
    let own_dm = format!(r#"{{"version":"0.1600.8","files":[{{"path":"data/a.json","size":9,"sha256":"{}"}}]}}"#, sha256_hex(b"old words")).into_bytes();
    let own_manifest = format!(r#"{{"version":"0.1600.8","artifacts":[{{"name":"data-manifest-v0.1600.8.json","sha256":"{}","size":{}}}]}}"#, sha256_hex(&own_dm), own_dm.len()).into_bytes();
    let server = serve(
        vec![
            (leak("/v0.1600.9/data-manifest-v0.1600.9.json".into()), new_dm.clone()),
            (leak("/v0.1600.8/data-manifest-v0.1600.8.json".into()), own_dm.clone()),
            (leak("/v0.1600.8/release-manifest.json".into()), own_manifest.clone()),
            (leak("/v0.1600.8/release-manifest.json.sig.json".into()), sign(&own_manifest)),
            (leak("/v0.1600.9/data/a.json".into()), new_words.clone()),
        ],
        Mode::Ranges,
    );
    let root = humanity_core::test_temp::dir("desktop_sync");
    std::fs::create_dir_all(root.path().join("data")).unwrap();
    std::fs::write(root.path().join("data/a.json"), b"old words").unwrap();
    let job = Job {
        tag: "v0.1600.9".into(),
        running: "0.1600.8".into(),
        data_manifest_url: Some(format!("{}/v0.1600.9/data-manifest-v0.1600.9.json", server.base)),
        own_manifest_url: format!("{}/v0.1600.8/release-manifest.json", server.base),
        own_sig_url: format!("{}/v0.1600.8/release-manifest.json.sig.json", server.base),
        own_data_manifest_url: format!("{}/v0.1600.8/data-manifest-v0.1600.8.json", server.base),
        root: root.path().to_path_buf(),
        updates: root.path().join("updates"),
        sources: vec![server.base.clone()],
        keys: pubs,
    };
    let signed: humanity_protocol::release_signature::ReleaseManifest =
        serde_json::from_str(&format!(r#"{{"version":"0.1600.9","artifacts":[{{"name":"data-manifest-v0.1600.9.json","sha256":"{}","size":{}}}]}}"#, sha256_hex(&new_dm), new_dm.len())).unwrap();
    assert_eq!(sync(&job, &signed, &mut |_| true), Ok(1));
    let ready = data_sync::ready_of(&data_sync::staging_dir(&job.updates, &job.tag)).expect("a ready mark");
    assert_eq!(ready.program, "0.1600.9", "the staged files are marked for the running program, so the new one never moves them in");
    assert_eq!(std::fs::read(root.path().join("data/a.json")).unwrap(), b"old words", "a file changed before the new program started");
    let nothing_held = |_: &str| false;
    let moved = data_sync::commit(&job.updates, root.path(), "0.1600.9", &data_sync::AtStart { held: &nothing_held, now: data_sync::now_secs() });
    assert_eq!(moved, data_sync::Commit::Moved { version: "0.1600.9".into(), files: 1 });
    assert_eq!(std::fs::read(root.path().join("data/a.json")).unwrap(), new_words);
}

fn no_releases() -> Result<Vec<ReleaseInfo>, String> {
    Ok(Vec::new())
}

/// A desktop release with the platform's binary, its signed manifest and data manifest.
fn desktop_release(tag: &str) -> ReleaseInfo {
    let asset = |name: &str, size: u64| ReleaseAsset { name: name.to_string(), browser_download_url: format!("https://example.invalid/{tag}/{name}"), size };
    let mut assets = vec![asset(MANIFEST_NAME, 900), asset(MANIFEST_SIG_NAME, 4_600)];
    if let Some(name) = desktop_asset_name() {
        assets.push(asset(name, 180_000_000));
    }
    ReleaseInfo { tag_name: tag.into(), name: tag.into(), body: String::new(), published_at: String::new(), assets, prerelease: false, draft: false }
}

/// A desktop updater (not a developer's build) with `version` offered.
fn offered_desktop(version: &str, mode: InstallMode) -> Updater {
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Desktop;
    u.feed = no_releases;
    u.hold_gate = |_| hold::Read::NoHold;
    u.dev_build = false;
    u.install_mode = mode;
    u.available_releases = vec![desktop_release(version)];
    u.evaluate_update();
    assert!(matches!(u.state, UpdateState::Available { .. }), "the release was not offered: {:?}", u.state);
    u
}

/// THE DESKTOP INSTALLS BY ITSELF BY DEFAULT, NEVER IN A DEVELOPER'S BUILD: a version offered with
/// Install by itself (the default) starts downloading by itself; Ask me first offers it and waits; a
/// developer's build offers it and waits; "Only while charging" on battery waits, saying why; a held
/// version never starts.
///
/// Seen red 2026-11-29 with the desktop never settling by itself: "the desktop did not download by
/// itself with Install by itself on".
#[test]
fn the_desktop_installs_by_itself_by_default_never_in_a_developers_build() {
    assert_eq!(Updater::new("0.1578.0").install_mode, InstallMode::ByItself, "Install by itself must be the default");
    let mut u = offered_desktop("v0.1601.0", InstallMode::ByItself);
    u.poll();
    assert!(matches!(u.state, UpdateState::Downloading { .. }), "the desktop did not download by itself with Install by itself on: {:?}", u.state);
    assert!(u.downloading_by_itself, "a download by itself was taken for one the person asked for");

    let mut u = offered_desktop("v0.1601.1", InstallMode::AskFirst);
    u.poll();
    assert!(matches!(u.state, UpdateState::Available { .. }), "Ask me first downloaded by itself: {:?}", u.state);

    let mut u = offered_desktop("v0.1601.2", InstallMode::ByItself);
    u.dev_build = true;
    u.poll();
    assert!(matches!(u.state, UpdateState::Available { .. }), "a developer's build downloaded a release by itself: {:?}", u.state);

    let mut u = offered_desktop("v0.1601.3", InstallMode::ByItself);
    u.charging_only = true;
    u.power = || false;
    u.poll();
    assert!(matches!(u.state, UpdateState::Available { .. }), "on battery with Only while charging it downloaded by itself: {:?}", u.state);
    assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.offer_charging"));
}

/// THE DESKTOP'S DOWNLOAD BY ITSELF IS TRIED AGAIN WHEN IT STOPS: a stop by itself (a dropped
/// connection, or the hold unreadable just before the swap, its checked download kept) goes back to the
/// offer and is tried again after the doubling wait, not stopped with Try again.
///
/// Seen red 2026-11-29 with the desktop's download by itself taken for one the person asked for:
/// "the desktop's download by itself stopped with Try again".
#[test]
fn the_desktops_download_by_itself_is_tried_again_when_it_stops() {
    let v = "v0.1601.4";
    let mut u = offered_desktop(v, InstallMode::ByItself);
    u.poll();
    assert!(matches!(u.state, UpdateState::Downloading { .. }));
    u.tx.send(UpdateMsg::Failed("app_update.failed_download", "whether the project held this version back could not be read (timed out); the download is kept".into())).unwrap();
    u.poll();
    assert!(matches!(&u.state, UpdateState::Available { version, .. } if version == v), "the desktop's download by itself stopped with Try again: {:?}", u.state);
    assert!(u.next_network_check.is_some_and(|t| t > std::time::Instant::now() + std::time::Duration::from_secs(30)), "it would try again at once, not after the wait");
}
