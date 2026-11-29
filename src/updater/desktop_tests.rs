//! The desktop's update: the files that changed come with the program, staged and moved in at the next
//! start (BUG-430), a person's edits kept, never blocking the program, from the release's data archive
//! when the files cannot come one by one; Install by itself, never in a developer's build or a rig's.

use super::*;
use crate::updater::test_server::{serve, sha256_hex, Mode, Server};
use crate::updater::*;
use std::io::Write;

fn listed(path: &str, bytes: &[u8]) -> DataFile {
    DataFile { path: path.into(), size: bytes.len() as u64, sha256: sha256_hex(bytes), world: false, compiled_in: false }
}

fn manifest(version: &str, files: Vec<DataFile>) -> DataManifest {
    DataManifest { version: version.into(), files }
}

/// THE DESKTOP FETCHES WHAT CHANGED BETWEEN THE RELEASES, NOTHING ELSE, AND KNOWS A PERSON'S EDIT: a
/// file changed between them is fetched where the folder holds it; a file new in the release is
/// fetched; a file unchanged between them is left alone even when the person edited it; a file the
/// folder never held and the running release had is not filled in; the compiled-in files are the
/// program's; the 3D world's files are the desktop's. A changed file the folder holds as neither
/// release lists it is the person's edit: still fetched, and named to be kept.
///
/// Seen red 2026-11-29 with plan fetching every file the folder lacks or holds differently: "an update
/// filled in a file this install never held: [\"assets/models/never_installed.glb\"]"; and with the keep
/// list left empty: "the person's edit of a changed file is not kept: []".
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
    write("data/edited_and_changed.json", b"the person's own words");
    write("assets/world/tree.glb", b"old tree");
    write("data/same.json", b"same");
    let mut world = listed("assets/world/tree.glb", b"new tree");
    world.world = true;
    let mut compiled = listed("data/items.csv", b"new items");
    compiled.compiled_in = true;
    let new = manifest(
        "0.1600.8",
        vec![
            listed("data/changed.json", b"new words"),
            listed("data/edited.json", b"shipped words"),
            listed("data/edited_and_changed.json", b"new shipped words"),
            listed("data/brand_new.json", b"hello"),
            listed("assets/models/never_installed.glb", b"glb v2"),
            listed("data/same.json", b"same"),
            world,
            compiled,
        ],
    );
    let own = manifest(
        "0.1600.7",
        vec![
            listed("data/changed.json", b"old words"),
            listed("data/edited.json", b"shipped words"),
            listed("data/edited_and_changed.json", b"old shipped words"),
            listed("assets/models/never_installed.glb", b"glb v1"),
            listed("data/same.json", b"same"),
            listed("assets/world/tree.glb", b"old tree"),
        ],
    );
    let (wanted, keep) = plan(&new, &own, root.path());
    let got: Vec<String> = wanted.files.into_iter().map(|f| f.path).collect();
    assert_eq!(
        got,
        vec!["data/changed.json", "data/edited_and_changed.json", "data/brand_new.json", "assets/world/tree.glb"],
        "an update filled in a file this install never held, or touched one that did not change: {got:?}"
    );
    assert_eq!(keep, vec!["data/edited_and_changed.json"], "the person's edit of a changed file is not kept: {keep:?}");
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

/// A release manifest of `version` listing each `(name, bytes)`.
fn release_manifest(version: &str, artifacts: &[(&str, &[u8])]) -> Vec<u8> {
    let list: Vec<serde_json::Value> = artifacts.iter().map(|(n, b)| serde_json::json!({ "name": n, "sha256": sha256_hex(b), "size": b.len() })).collect();
    serde_json::to_vec(&serde_json::json!({ "version": version, "artifacts": list })).unwrap()
}

fn data_manifest(version: &str, files: &[DataFile]) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({ "version": version, "files": files })).unwrap()
}

/// What a desktop sync test needs: a release v0.1600.9 over a running v0.1600.8, served from 127.0.0.1.
struct Setup {
    job: Job,
    signed: humanity_protocol::release_signature::ReleaseManifest,
    server: Server,
    root: humanity_core::test_temp::TempPath,
}

/// A desktop at v0.1600.8 whose folder holds `held` (path, bytes), the running release listing `own`,
/// the new release v0.1600.9 listing `new`; the server also answers `extra`. The running release's
/// signed manifest is served only when `own_readable`.
fn setup(tag: &str, held: &[(&str, &[u8])], own: &[(&str, &[u8])], new: &[(&str, &[u8])], extra: Vec<(&'static str, Vec<u8>)>, own_readable: bool) -> Setup {
    let (pubs, sign) = keys();
    let new_files: Vec<DataFile> = new.iter().map(|(p, b)| listed(p, b)).collect();
    let own_files: Vec<DataFile> = own.iter().map(|(p, b)| listed(p, b)).collect();
    let new_dm = data_manifest("0.1600.9", &new_files);
    let own_dm = data_manifest("0.1600.8", &own_files);
    let own_manifest = release_manifest("0.1600.8", &[("data-manifest-v0.1600.8.json", &own_dm)]);
    let mut files = vec![
        (leak("/v0.1600.9/data-manifest-v0.1600.9.json".into()), new_dm.clone()),
        (leak("/v0.1600.8/data-manifest-v0.1600.8.json".into()), own_dm),
    ];
    if own_readable {
        files.push((leak("/v0.1600.8/release-manifest.json".into()), own_manifest.clone()));
        files.push((leak("/v0.1600.8/release-manifest.json.sig.json".into()), sign(&own_manifest)));
    }
    files.extend(extra);
    let server = serve(files, Mode::Ranges);
    let root = humanity_core::test_temp::dir(tag);
    for (p, b) in held {
        let at = root.path().join(p);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, b).unwrap();
    }
    let job = Job {
        tag: "v0.1600.9".into(),
        running: "0.1600.8".into(),
        data_manifest_url: Some(format!("{}/v0.1600.9/data-manifest-v0.1600.9.json", server.base)),
        own_manifest_url: format!("{}/v0.1600.8/release-manifest.json", server.base),
        own_sig_url: format!("{}/v0.1600.8/release-manifest.json.sig.json", server.base),
        own_data_manifest_url: format!("{}/v0.1600.8/data-manifest-v0.1600.8.json", server.base),
        archive_urls: Vec::new(),
        archive_size: 0,
        root: root.path().to_path_buf(),
        updates: root.path().join("updates"),
        sources: vec![server.base.clone()],
        keys: pubs,
    };
    let signed = serde_json::from_slice(&release_manifest("0.1600.9", &[("data-manifest-v0.1600.9.json", &new_dm)])).unwrap();
    Setup { job, signed, server, root }
}

fn nothing_held(_: &str) -> bool {
    false
}

fn move_in(s: &Setup) -> data_sync::Commit {
    data_sync::commit(&s.job.updates, s.root.path(), "0.1600.9", &data_sync::AtStart { held: &nothing_held, now: data_sync::now_secs(), drop_held_programs: true })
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
    let s = setup(
        "desktop_sync",
        &[("data/a.json", b"old words")],
        &[("data/a.json", b"old words")],
        &[("data/a.json", b"new words")],
        vec![(leak("/v0.1600.9/data/a.json".into()), b"new words".to_vec())],
        true,
    );
    assert_eq!(sync(&s.job, &s.signed, &mut |_| true), Ok(Synced::Staged { files: 1, kept: 0 }));
    let ready = data_sync::ready_of(&data_sync::staging_dir(&s.job.updates, &s.job.tag)).expect("a ready mark");
    assert_eq!(ready.program, "0.1600.9", "the staged files are marked for the running program, so the new one never moves them in");
    assert_eq!(std::fs::read(s.root.path().join("data/a.json")).unwrap(), b"old words", "a file changed before the new program started");
    assert_eq!(move_in(&s), data_sync::Commit::Moved { version: "0.1600.9".into(), files: 1 });
    assert_eq!(std::fs::read(s.root.path().join("data/a.json")).unwrap(), b"new words");
}

/// A PERSON'S EDIT OF A FILE THE RELEASE REPLACES IS KEPT, AND SAID ONCE (2026-11-29, the critic's third
/// look: it was overwritten): the new version takes its place, and the person's copy goes to
/// `kept-edits/v0.1600.9/` beside the data folder, which the line names once.
///
/// Seen red 2026-11-29 with the kept copy removed like the others: "the person's copy is gone".
#[test]
fn a_persons_edit_of_a_replaced_file_is_kept() {
    let s = setup(
        "desktop_kept_edit",
        &[("data/a.json", b"my own words")],
        &[("data/a.json", b"old words")],
        &[("data/a.json", b"new words")],
        vec![(leak("/v0.1600.9/data/a.json".into()), b"new words".to_vec())],
        true,
    );
    assert_eq!(sync(&s.job, &s.signed, &mut |_| true), Ok(Synced::Staged { files: 1, kept: 1 }));
    assert_eq!(move_in(&s), data_sync::Commit::Moved { version: "0.1600.9".into(), files: 1 });
    assert_eq!(std::fs::read(s.root.path().join("data/a.json")).unwrap(), b"new words");
    let kept = s.root.path().join(data_sync::KEPT_EDITS_DIR).join("v0.1600.9").join("data/a.json");
    assert_eq!(std::fs::read(&kept).ok().as_deref(), Some(&b"my own words"[..]), "the person's copy is gone");
    let said = data_sync::take_kept(&s.job.updates);
    assert!(said.as_ref().is_some_and(|(n, folder)| *n == 1 && folder.contains(data_sync::KEPT_EDITS_DIR)), "the line is not told: {said:?}");
    assert_eq!(data_sync::take_kept(&s.job.updates), None, "said twice");
}

/// WITHOUT THE RUNNING RELEASE'S MANIFEST NOTHING IS REPLACED BLIND (2026-11-29, the critic's third
/// look): an edit cannot be told from an old file then, so the sync stages nothing, says why, and the
/// folder stays as it is (the program still updates: download_and_apply goes on).
///
/// Seen red 2026-11-29 with an unreadable manifest taken as an empty one: "a file was replaced blind:
/// Ok(Staged { files: 1, kept: 0 })".
#[test]
fn without_the_running_releases_manifest_nothing_is_replaced_blind() {
    let s = setup(
        "desktop_blind",
        &[("data/a.json", b"my own words")],
        &[("data/a.json", b"old words")],
        &[("data/a.json", b"new words")],
        vec![(leak("/v0.1600.9/data/a.json".into()), b"new words".to_vec())],
        false,
    );
    let got = sync(&s.job, &s.signed, &mut |_| true);
    assert!(matches!(&got, Ok(Synced::Skipped(why)) if why.contains("blind")), "a file was replaced blind: {got:?}");
    assert!(data_sync::ready_of(&data_sync::staging_dir(&s.job.updates, &s.job.tag)).is_none(), "something was staged");
    assert_eq!(move_in(&s), data_sync::Commit::Nothing);
    assert_eq!(std::fs::read(s.root.path().join("data/a.json")).unwrap(), b"my own words");
}

/// One tar header (ustar), as GNU tar writes the release's data archive.
fn tar_header(name: &str, size: u64, kind: u8) -> [u8; 512] {
    let mut h = [0u8; 512];
    h[..name.len()].copy_from_slice(name.as_bytes());
    h[100..107].copy_from_slice(b"0000644");
    h[108..115].copy_from_slice(b"0000000");
    h[116..123].copy_from_slice(b"0000000");
    h[124..135].copy_from_slice(format!("{size:011o}").as_bytes());
    h[136..147].copy_from_slice(b"00000000000");
    h[156] = kind;
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    h[148..156].copy_from_slice(b"        ");
    let sum: u32 = h.iter().map(|&b| b as u32).sum();
    h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    h
}

fn pad(tar: &mut Vec<u8>) {
    tar.resize(tar.len().div_ceil(512) * 512, 0);
}

/// A gzipped tar of `entries` (a name over 100 bytes goes through a GNU long-name entry, as GNU tar
/// writes it), then `kinds`: (name, kind) entries of no bytes.
fn tar_gz(entries: &[(&str, &[u8])], kinds: &[(&str, u8)]) -> Vec<u8> {
    let mut tar = Vec::new();
    for (name, body) in entries {
        if name.len() > 99 {
            let long = format!("{name}\0");
            tar.extend(tar_header("././@LongLink", long.len() as u64, b'L'));
            tar.extend(long.as_bytes());
            pad(&mut tar);
            tar.extend(tar_header(&name[..99], body.len() as u64, b'0'));
        } else {
            tar.extend(tar_header(name, body.len() as u64, b'0'));
        }
        tar.extend_from_slice(body);
        pad(&mut tar);
    }
    for (name, kind) in kinds {
        tar.extend(tar_header(name, 0, *kind));
    }
    tar.extend([0u8; 1024]);
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(&tar).unwrap();
    gz.finish().unwrap()
}

const LONG: &str = "assets/models/structures/a_folder_with_a_long_name/and_another_one_below_it/the_model_itself_v2.glb";

/// THE FILES COME FROM THE RELEASE'S DATA ARCHIVE WHEN THEY CANNOT COME ONE BY ONE (2026-11-29, the
/// critic's third look: a host that refused them blocked the program's update for good): the raw file
/// host answers nothing, the first address of the archive fails, the second serves it, and every file
/// wanted is staged from it, checked as it is unpacked, the files it holds besides read past.
///
/// Seen red 2026-11-29 with a failed one-by-one fetch ending the sync: "the files did not come from the
/// archive: Ok(Skipped(\"Download error: .../data/a.json: status code 404 Not Found\"))".
#[test]
fn the_files_come_from_the_data_archive_when_they_cannot_come_one_by_one() {
    let (a, b) = (b"new words".to_vec(), b"a long-named model".to_vec());
    let archive = tar_gz(&[("data/unwanted.json", b"read past"), ("data/a.json", &a), (LONG, &b)], &[("data/a_folder", b'5')]);
    let mut s = setup(
        "desktop_archive",
        &[("data/a.json", b"old words")],
        &[("data/a.json", b"old words")],
        &[("data/a.json", &a), (LONG, &b)],
        vec![(leak("/release/HumanityOS-data-v0.1600.9.tar.gz".into()), archive.clone())],
        true,
    );
    s.job.archive_urls = vec![format!("{}/gone/HumanityOS-data-v0.1600.9.tar.gz", s.server.base), format!("{}/release/HumanityOS-data-v0.1600.9.tar.gz", s.server.base)];
    s.job.archive_size = archive.len() as u64;
    let got = sync(&s.job, &s.signed, &mut |_| true);
    assert_eq!(got, Ok(Synced::Staged { files: 2, kept: 0 }), "the files did not come from the archive: {got:?}");
    assert_eq!(move_in(&s), data_sync::Commit::Moved { version: "0.1600.9".into(), files: 2 });
    assert_eq!(std::fs::read(s.root.path().join("data/a.json")).unwrap(), a);
    assert_eq!(std::fs::read(s.root.path().join(LONG)).unwrap(), b);
    assert!(!s.root.path().join("data/unwanted.json").exists(), "a file the release did not change was unpacked");
}

/// A RELEASE THAT CHANGES THOUSANDS OF FILES COMES FROM ITS ARCHIVE: more than data_sync's MAX_FILES
/// are not fetched one by one at all.
///
/// Seen red 2026-11-29 with the count not asked: "2001 files were asked for one by one".
#[test]
fn a_release_that_changes_thousands_of_files_comes_from_its_archive() {
    let names: Vec<String> = (0..=data_sync::MAX_FILES).map(|i| format!("data/many/f{i:05}.txt")).collect();
    let bodies: Vec<Vec<u8>> = names.iter().map(|n| n.as_bytes().to_vec()).collect();
    let entries: Vec<(&str, &[u8])> = names.iter().map(String::as_str).zip(bodies.iter().map(Vec::as_slice)).collect();
    let archive = tar_gz(&entries, &[]);
    let mut s = setup("desktop_many", &[], &[], &entries, vec![(leak("/release/data.tar.gz".into()), archive.clone())], true);
    s.job.archive_urls = vec![format!("{}/release/data.tar.gz", s.server.base)];
    s.job.archive_size = archive.len() as u64;
    assert_eq!(sync(&s.job, &s.signed, &mut |_| true), Ok(Synced::Staged { files: names.len(), kept: 0 }));
    let one_by_one = s.server.seen.lock().unwrap().iter().filter(|(p, _)| p.contains("/data/many/")).count();
    assert_eq!(one_by_one, 0, "{one_by_one} files were asked for one by one");
}

/// A FILE IN THE ARCHIVE THAT IS NOT THE SIGNED ONE REFUSES THE RELEASE, AND A LINK IN IT IS NEVER
/// WRITTEN: other bytes for a wanted file are refused for good (nothing staged); an archive holding a
/// link is not read on (and the program still updates, its files skipped).
///
/// Seen red 2026-11-29 with an archive's other bytes taken as a failed fetch: "the archive's other bytes
/// did not refuse the release: Ok(Skipped(...))".
#[test]
fn an_archive_file_that_is_not_the_signed_one_refuses_the_release() {
    let archive = tar_gz(&[("data/a.json", b"other words")], &[]);
    let mut s = setup("desktop_archive_bad", &[("data/a.json", b"old words")], &[("data/a.json", b"old words")], &[("data/a.json", b"new words")], vec![(leak("/release/data.tar.gz".into()), archive.clone())], true);
    s.job.archive_urls = vec![format!("{}/release/data.tar.gz", s.server.base)];
    s.job.archive_size = archive.len() as u64;
    let got = sync(&s.job, &s.signed, &mut |_| true);
    assert!(matches!(&got, Err(Refused(why)) if why.contains("data/a.json")), "the archive's other bytes did not refuse the release: {got:?}");
    assert!(data_sync::ready_of(&data_sync::staging_dir(&s.job.updates, &s.job.tag)).is_none());

    let linked = tar_gz(&[], &[("data/a.json", b'2')]);
    let mut s = setup("desktop_archive_link", &[("data/a.json", b"old words")], &[("data/a.json", b"old words")], &[("data/a.json", b"new words")], vec![(leak("/release/data.tar.gz".into()), linked.clone())], true);
    s.job.archive_urls = vec![format!("{}/release/data.tar.gz", s.server.base)];
    s.job.archive_size = linked.len() as u64;
    let got = sync(&s.job, &s.signed, &mut |_| true);
    assert!(matches!(&got, Ok(Synced::Skipped(why)) if why.contains("kind")), "an archive holding a link was read on: {got:?}");
}

/// FILES THAT CANNOT COME NEVER HOLD THE PROGRAM BACK (2026-11-29, the critic's third look: a failed
/// data sync failed the whole download, so the security update never landed): neither the raw file
/// host nor any archive serves them, and the sync says so and lets the program update; the line then
/// says the files stayed as they were.
///
/// Seen red 2026-11-29 with a failed archive refusing the release: "files that cannot come held the
/// program back: Err(Refused(...))".
#[test]
fn files_that_cannot_come_never_hold_the_program_back() {
    let s = setup("desktop_no_files", &[("data/a.json", b"old words")], &[("data/a.json", b"old words")], &[("data/a.json", b"new words")], vec![], true);
    let got = sync(&s.job, &s.signed, &mut |_| true);
    assert!(matches!(&got, Ok(Synced::Skipped(_))), "files that cannot come held the program back: {got:?}");
    assert_eq!(std::fs::read(s.root.path().join("data/a.json")).unwrap(), b"old words");

    let mut u = Updater::new("0.1600.8");
    u.target = UpdateTarget::Desktop;
    u.state = UpdateState::Downloading { version: "v0.1600.9".into(), progress: 0.5 };
    u.tx.send(UpdateMsg::FilesSkipped("v0.1600.9".into(), "the raw file host refused".into())).unwrap();
    u.tx.send(UpdateMsg::Applied("v0.1600.9".into())).unwrap();
    u.poll();
    assert!(matches!(&u.state, UpdateState::Ready { version } if version == "v0.1600.9"), "the program did not update: {:?}", u.state);
    assert_eq!(u.note_shown(), Some(("app_update.ready_desktop_files_skipped", "the raw file host refused")));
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

/// A BOOT A SCRIPT STARTED TO CHECK AN EXE NEVER UPDATES BY ITSELF (2026-11-29, the critic's third
/// look): a rig and `just launch-bg` set HUMANITY_NO_HANDOFF (every one does: rig-boot.test.js), and
/// such a build counts as a developer's; so does an exe under a source tree or a data folder that is not
/// its own; an installed copy with none of those updates by itself.
///
/// Seen red 2026-11-29 with the variable not asked: "a rig's boot would update itself".
#[test]
fn a_boot_a_script_started_never_updates_by_itself() {
    assert!(never_by_itself(false, Some("1"), true), "a rig's boot would update itself");
    assert!(never_by_itself(true, None, true), "a build in a source tree would update itself");
    assert!(never_by_itself(false, None, false), "a build whose data folder is not its own would update itself");
    assert!(!never_by_itself(false, None, true) && !never_by_itself(false, Some("0"), true), "an installed copy never updates by itself");
}

/// THE DESKTOP'S DOWNLOAD BY ITSELF IS TRIED AGAIN WHEN THE CONNECTION STOPS IT, NEVER WHEN IT WAS
/// REFUSED: a stop by itself (a dropped connection, or the hold unreadable just before the swap, its
/// checked download kept) goes back to the offer and is tried again after the doubling wait, not
/// stopped with Try again; a refusal that is final for the release (its bytes not the signed ones, its
/// record not checking out or not listing the program, a file not the signed one, a swap that failed)
/// stops with its own words and is not tried again (2026-11-29, the critic's third look: those were
/// fetched whole again every few minutes, forever, under "the connection dropped").
///
/// Seen red 2026-11-29 with every stop tried again: "a final refusal (app_update.not_signed_release)
/// was tried again: Available { ... }".
#[test]
fn the_desktops_download_by_itself_is_tried_again_only_when_the_connection_stopped_it() {
    let v = "v0.1601.4";
    let mut u = offered_desktop(v, InstallMode::ByItself);
    u.poll();
    assert!(matches!(u.state, UpdateState::Downloading { .. }));
    u.tx.send(UpdateMsg::Failed("app_update.failed_download", "whether the project held this version back could not be read (timed out); the download is kept".into())).unwrap();
    u.poll();
    assert!(matches!(&u.state, UpdateState::Available { version, .. } if version == v), "the desktop's download by itself stopped with Try again: {:?}", u.state);
    assert!(u.next_network_check.is_some_and(|t| t > std::time::Instant::now() + std::time::Duration::from_secs(30)), "it would try again at once, not after the wait");

    for key in ["app_update.not_signed_release", "app_update.release_record_invalid", "app_update.release_not_listed", "app_update.file_mismatch_desktop", "app_update.swap_failed"] {
        let mut u = offered_desktop(v, InstallMode::ByItself);
        u.poll();
        u.tx.send(UpdateMsg::Failed(key, "refused".into())).unwrap();
        u.poll();
        assert!(matches!(&u.state, UpdateState::Failed { key: k, .. } if *k == key), "a final refusal ({key}) was tried again: {:?}", u.state);
        assert!(!humanity_core::i18n::t(key).starts_with("app_update."), "{key} has no words");
    }
}

/// An exe and the exe a swap replaced, in a folder of their own.
fn swapped(tag: &str, exe_words: &[u8], old_words: &[u8]) -> (humanity_core::test_temp::TempPath, std::path::PathBuf) {
    let dir = humanity_core::test_temp::dir(tag);
    let exe = dir.path().join("HumanityOS.exe");
    std::fs::write(&exe, exe_words).unwrap();
    std::fs::write(old_exe(&exe), old_words).unwrap();
    (dir, exe)
}

fn holds_msg(version: &str, held: bool) -> UpdateMsg {
    UpdateMsg::Holds(vec![(version.into(), hold::Read::Checked(humanity_protocol::release_hold::ReleaseHold::new(version, held, "The chat page closes on start.", 100)))])
}

/// A HOLD READ AFTER THE SWAP PUTS THE VERSION BEFORE IT BACK (2026-11-29, the critic's third look: the
/// held version ran at the next start): the version waiting to start (Ready) is held, so the exe it
/// replaced, kept, takes its place again, and nothing waits to start.
///
/// Seen red 2026-11-29 with obey_holds leaving a desktop's swap: "the held version is still in place".
#[test]
fn a_hold_read_after_the_swap_puts_the_version_before_it_back() {
    let (_dir, exe) = swapped("held_after_swap", b"v0.1600.9, held", b"v0.1600.8, running");
    let mut u = Updater::new("0.1600.8");
    u.target = UpdateTarget::Desktop;
    u.feed = no_releases;
    u.exe_path = exe.clone();
    u.state = UpdateState::Ready { version: "v0.1600.9".into() };
    u.tx.send(holds_msg("0.1600.9", true)).unwrap();
    u.poll();
    assert_eq!(std::fs::read(&exe).unwrap(), b"v0.1600.8, running", "the held version is still in place");
    assert!(!old_exe(&exe).exists(), "the kept exe stayed beside it");
    assert!(!matches!(u.state, UpdateState::Ready { .. }), "a held version still waits to start: {:?}", u.state);
}

/// A HELD VERSION FOUND RUNNING IS ROLLED BACK, AT START OR WHEN ITS HOLD IS READ: the version before
/// it, kept since the swap, takes its place again; the held one is put aside; the line says so; at
/// start it says nothing of "Updated to"; and a developer's build (as this test runs) does not restart
/// itself.
///
/// Seen red 2026-11-29 without the roll back at start: "a held version found running at start is still
/// in place".
#[test]
fn a_held_version_found_running_is_rolled_back() {
    let (_dir, exe) = swapped("held_at_start", b"v0.1600.9, held", b"v0.1600.8");
    let mut u = Updater::new("0.1600.9");
    u.target = UpdateTarget::Desktop;
    u.feed = no_releases;
    u.exe_path = exe.clone();
    u.holds = vec![humanity_protocol::release_hold::ReleaseHold::new("0.1600.9", true, "", 100)];
    u.take_updated_at_start();
    assert_eq!(std::fs::read(&exe).unwrap(), b"v0.1600.8", "a held version found running at start is still in place");
    assert_eq!(std::fs::read(held_exe(&exe)).ok().as_deref(), Some(&b"v0.1600.9, held"[..]), "the held version was not put aside");
    assert_eq!(u.rolled_back.as_deref(), Some("0.1600.9"));
    assert!(u.offer_shown() && u.updated_to.is_none(), "the line does not say it, or says Updated to");
    assert!(!u.leave_held_at_start(), "a developer's build restarted itself");

    let (_dir, exe) = swapped("held_while_running", b"v0.1600.9, held", b"v0.1600.8");
    let mut u = Updater::new("0.1600.9");
    u.target = UpdateTarget::Desktop;
    u.feed = no_releases;
    u.exe_path = exe.clone();
    u.tx.send(holds_msg("0.1600.9", true)).unwrap();
    u.poll();
    assert_eq!(std::fs::read(&exe).unwrap(), b"v0.1600.8", "a hold read while the held version runs left it in place");
}

/// THE EXE A SWAP REPLACED IS KEPT UNTIL A HOLD READ COMES BACK CLEAR (2026-11-29, the critic's third
/// look: a start deleted it, so a hold that came after the swap had nothing to go back to): a start
/// keeps it (and removes a held version put aside); a read of the running version's hold still pending
/// keeps it; a clear read removes it; and the exe a swap of THIS run replaced (the one running) is
/// never removed by a clear read of the running version.
///
/// Seen red 2026-11-29 against the start that deleted it: "a start removed the exe kept for a hold".
#[test]
fn the_exe_a_swap_replaced_is_kept_until_a_hold_read_comes_back_clear() {
    let (_dir, exe) = swapped("kept_until_clear", b"v0.1600.9", b"v0.1600.8");
    std::fs::write(held_exe(&exe), b"a held version put aside").unwrap();
    Updater::cleanup_desktop_leftovers(&exe);
    assert!(old_exe(&exe).exists(), "a start removed the exe kept for a hold");
    assert!(!held_exe(&exe).exists(), "a held version put aside was kept");

    let mut u = Updater::new("0.1600.9");
    u.target = UpdateTarget::Desktop;
    u.feed = no_releases;
    u.hold_reader = |listed| listed.into_iter().map(|(v, _, _)| (v, hold::Read::Unreachable("timed out".into()))).collect();
    let mut release = desktop_release("v0.1600.9");
    release.assets.push(ReleaseAsset { name: humanity_protocol::release_hold::HOLD_NAME.into(), browser_download_url: "https://example.invalid/h".into(), size: 1 });
    release.assets.push(ReleaseAsset { name: humanity_protocol::release_hold::HOLD_SIG_NAME.into(), browser_download_url: "https://example.invalid/s".into(), size: 1 });
    u.exe_path = exe.clone();
    u.tx.send(UpdateMsg::Releases(vec![release])).unwrap();
    u.poll();
    assert!(old_exe(&exe).exists(), "a pending read of the running version's hold removed the kept exe");
    u.tx.send(holds_msg("0.1600.9", false)).unwrap();
    u.poll();
    assert!(!old_exe(&exe).exists(), "a clear read left the kept exe");

    let (_dir, exe) = swapped("kept_this_run", b"v0.1600.9", b"v0.1600.8, running");
    let mut u = Updater::new("0.1600.8");
    u.target = UpdateTarget::Desktop;
    u.feed = no_releases;
    u.exe_path = exe.clone();
    u.state = UpdateState::Downloading { version: "v0.1600.9".into(), progress: 1.0 };
    u.tx.send(UpdateMsg::Applied("v0.1600.9".into())).unwrap();
    u.tx.send(UpdateMsg::Releases(vec![desktop_release("v0.1600.8"), desktop_release("v0.1600.9")])).unwrap();
    u.poll();
    assert!(old_exe(&exe).exists(), "a clear read of the running version removed the exe it is running from");
}

/// What a test's desktop download (download_and_apply) needs: the program and its signed record served
/// from 127.0.0.1, its exe in a folder of its own.
struct Download {
    job: DesktopDownload,
    server: Server,
    _dir: humanity_core::test_temp::TempPath,
}

const ASSET: &str = "HumanityOS-test-x64";

/// The program `served` at /v0.1600.9/<ASSET>, the signed record listing `listed_as` for it (None: not
/// listed), the exe in place "v0.1600.8".
fn download(tag: &str, served: &[u8], listed_as: Option<&[u8]>) -> Download {
    let (pubs, sign) = keys();
    let manifest = match listed_as {
        Some(bytes) => release_manifest("0.1600.9", &[(ASSET, bytes)]),
        None => release_manifest("0.1600.9", &[("HumanityOS-other-x64", b"another program")]),
    };
    let server = serve(
        vec![(leak(format!("/v0.1600.9/{ASSET}")), served.to_vec()), (leak("/v0.1600.9/release-manifest.json".into()), manifest.clone()), (leak("/v0.1600.9/release-manifest.json.sig.json".into()), sign(&manifest))],
        Mode::Ranges,
    );
    let dir = humanity_core::test_temp::dir(tag);
    let exe = dir.path().join("HumanityOS.exe");
    std::fs::write(&exe, b"v0.1600.8").unwrap();
    let job = DesktopDownload {
        version: "v0.1600.9".into(),
        asset_name: ASSET.into(),
        urls: vec![format!("{}/v0.1600.9/{ASSET}", server.base)],
        size: served.len() as u64,
        manifest_url: Some(format!("{}/v0.1600.9/release-manifest.json", server.base)),
        sig_url: Some(format!("{}/v0.1600.9/release-manifest.json.sig.json", server.base)),
        keys: pubs,
        exe_path: exe,
        charging: None,
        gate: |_| hold::Read::NoHold,
        notes: NotesJob::default(),
        files: None,
    };
    Download { job, server, _dir: dir }
}

fn reply() -> (Reply, std::sync::mpsc::Receiver<UpdateMsg>) {
    let (tx, rx) = std::sync::mpsc::channel();
    (Reply { tx, waker: Waker::default() }, rx)
}

/// A program the size of a real one (over MIN_BINARY_SIZE).
fn program(seed: u8) -> Vec<u8> {
    let mut p = crate::updater::test_server::sample(1_200_000);
    p[0] = seed;
    p
}

/// THE SIGNED RECORD IS CHECKED BEFORE THE PROGRAM DOWNLOADS, AND A REFUSAL IS FINAL (2026-11-29, the
/// critic's third look): a record that does not list this program refuses the release without a byte
/// of the program fetched; bytes that are not the signed ones are deleted and refused with words of
/// their own, never "the connection dropped"; the signed ones are swapped in, the exe before them kept
/// for a hold that comes later.
///
/// Seen red 2026-11-29 with the listing not checked before the download: "not refused as not listed:
/// Ok(())" (the program fetched and swapped in).
#[test]
fn the_signed_record_is_checked_before_the_program_downloads_and_a_refusal_is_final() {
    let p = program(1);
    let d = download("dl_not_listed", &p, None);
    let (r, _rx) = reply();
    let got = download_and_apply(&d.job, &r);
    assert!(matches!(&got, Err(f) if f.key == "app_update.release_not_listed"), "not refused as not listed: {got:?}");
    assert_eq!(d.server.ranges_for(&format!("/v0.1600.9/{ASSET}")), Vec::<Option<String>>::new(), "the program was fetched for a release whose record does not list it: {:?}", d.server.ranges_for(&format!("/v0.1600.9/{ASSET}")));

    let d = download("dl_other_bytes", &p, Some(&program(2)));
    let got = download_and_apply(&d.job, &r);
    assert!(matches!(&got, Err(f) if f.key == "app_update.not_signed_release"), "other bytes not refused as not the signed release: {got:?}");
    assert_eq!(std::fs::read(&d.job.exe_path).unwrap(), b"v0.1600.8", "other bytes were swapped in");
    let leftovers: Vec<_> = std::fs::read_dir(d.job.exe_path.parent().unwrap()).unwrap().flatten().map(|e| e.file_name()).filter(|n| n != "HumanityOS.exe").collect();
    assert!(leftovers.is_empty(), "the refused bytes were kept: {leftovers:?}");

    let d = download("dl_signed", &p, Some(&p));
    download_and_apply(&d.job, &r).expect("the signed program goes in");
    assert_eq!(std::fs::read(&d.job.exe_path).unwrap(), p);
    assert_eq!(std::fs::read(old_exe(&d.job.exe_path)).ok().as_deref(), Some(&b"v0.1600.8"[..]), "the exe before it was not kept");
}

/// ONLY WHILE CHARGING STOPS THE DESKTOP'S DOWNLOAD WHEN THE CHARGER COMES OUT (2026-11-29, the critic:
/// its progress always went on): asked at each percent, unplugged, the download stops cleanly with the
/// charger's own key (tried again on the charger), its part kept for the next try.
///
/// Seen red 2026-11-29 with the progress always going on: "the download went on off the charger: Ok(())".
#[test]
fn only_while_charging_stops_the_desktops_download_off_the_charger() {
    let p = program(3);
    let mut d = download("dl_unplugged", &p, Some(&p));
    d.job.charging = Some(|| false);
    let (r, _rx) = reply();
    let got = download_and_apply(&d.job, &r);
    assert!(matches!(&got, Err(f) if f.key == phone::UNPLUGGED_KEY), "the download went on off the charger: {got:?}");
    assert_eq!(std::fs::read(&d.job.exe_path).unwrap(), b"v0.1600.8");
    let part = d.job.exe_path.parent().unwrap().join(format!("{}0.1600.9.part", desktop_part_prefix(&d.job.exe_path)));
    assert!(part.exists(), "the part was not kept for the next try");
}
