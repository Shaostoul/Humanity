//! The desktop's update: the files that changed come with the program, staged and moved in at the next
//! start (BUG-430), a person's edits kept, never blocking the program, from the release's data archive
//! when the files cannot come one by one; Install by itself, never in a developer's build or a rig's.

use super::*;
use crate::updater::test_server::{serve, sha256_hex, Mode, Server};
use crate::updater::*;
use std::io::Write;

fn listed(path: &str, bytes: &[u8]) -> DataFile {
    DataFile { path: path.into(), size: bytes.len() as u64, sha256: sha256_hex(bytes), world: false, compiled_in: false, optional: false }
}

fn manifest(version: &str, files: Vec<DataFile>) -> DataManifest {
    DataManifest { version: version.into(), files }
}

/// THE DESKTOP FETCHES WHAT DIFFERS FROM WHAT ITS FOLDER HOLDS, NOTHING ELSE, AND KNOWS A PERSON'S EDIT
/// (`held`: what the folder holds untouched, data_sync.rs `Held`): an untouched file the release
/// changes is fetched; a file the folder does not have is fetched, whether new to the release or one
/// the install never had (the critic's fifth look: those were never fetched), unless an update wrote it
/// there before (the person removed it); a file the person edited that the release does not change is
/// left alone; the compiled-in files are the program's; the 3D world's files are the desktop's. A file
/// the person edited that the release does change is fetched, and named to be kept.
///
/// Seen red 2026-11-29 with plan fetching every file the folder lacks or holds differently: "an update
/// filled in a file this install never held: [\"assets/models/never_installed.glb\"]"; with the keep
/// list left empty: "the person's edit of a changed file is not kept: []"; and with every file the
/// install's release listed counted as held: "a file this install never had was not fetched, ..." (the
/// fifth look; the never-installed model is now fetched).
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
    // An update wrote this one, and the person removed it.
    let removed = listed("data/removed.json", b"an update's words");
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
            removed.clone(),
            world,
            compiled,
        ],
    );
    let base_files: std::collections::BTreeMap<String, String> = [
        listed("data/changed.json", b"old words"),
        listed("data/edited.json", b"shipped words"),
        listed("data/edited_and_changed.json", b"old shipped words"),
        listed("assets/models/never_installed.glb", b"glb v1"),
        listed("data/same.json", b"same"),
        listed("assets/world/tree.glb", b"old tree"),
    ]
    .into_iter()
    .map(|f| (f.path, f.sha256))
    .collect();
    let held = Held { base: None, base_files, files: [(removed.path.clone(), removed.sha256.clone())].into_iter().collect() };
    let Planned { wanted, keep, never_had } = plan(&new, &held, root.path());
    let got: Vec<String> = wanted.files.into_iter().map(|f| f.path).collect();
    assert_eq!(
        got,
        vec!["data/changed.json", "data/edited_and_changed.json", "data/brand_new.json", "assets/world/tree.glb"],
        "a removed file was filled in again, or one that did not change was touched: {got:?}"
    );
    let never: Vec<String> = never_had.files.into_iter().map(|f| f.path).collect();
    assert_eq!(never, vec!["assets/models/never_installed.glb"], "a file this install never had was not found: {never:?}");
    assert_eq!(keep, vec!["data/edited_and_changed.json"], "the person's edit of a changed file is not kept: {keep:?}");
}

/// A DESKTOP THAT NEVER HAD THE MAP PACKS GETS THEM; ONE WHOSE PERSON REMOVED THEM DOES NOT (the seam
/// review, 2026-12-09). The packs are optional so the PHONE never fetches them unasked, and the desktop
/// asked the same question: a bare program (holding only what it unpacks itself) was never offered
/// them, and its 3D world quietly drew the coarse ground. "Remove" on Settings > Data only has to
/// stick: the removal leaves a mark in the packs' folder (`data_sync::REMOVED_MARK`), and only that
/// keeps a desktop from fetching them.
///
/// Seen red 2026-12-09 against `plan` as merged: "a desktop that never had the map packs was not
/// offered them: []".
#[test]
fn a_desktop_that_never_had_the_map_packs_gets_them_unless_the_person_removed_them() {
    let root = humanity_core::test_temp::dir("desktop_plan_packs");
    let mut pack = listed("data/maps/packs/f00-000001.hmpack", b"a map pack");
    pack.optional = true;
    let new = manifest("0.1600.8", vec![pack.clone()]);
    // The install's own release listed the pack: a bare program never unpacked it.
    let held = Held { base: None, base_files: [(pack.path.clone(), pack.sha256.clone())].into_iter().collect(), files: Default::default() };
    let never: Vec<String> = plan(&new, &held, root.path()).never_had.files.into_iter().map(|f| f.path).collect();
    assert_eq!(never, vec![pack.path.clone()], "a desktop that never had the map packs was not offered them: {never:?}");
    // With no record of the install's files at all, it is simply fetched.
    let wanted: Vec<String> = plan(&new, &Held::default(), root.path()).wanted.files.into_iter().map(|f| f.path).collect();
    assert_eq!(wanted, vec![pack.path.clone()], "a desktop with no record was not given the map packs: {wanted:?}");

    // The person removed them on Settings > Data: they stay removed.
    let dir = root.path().join("data/maps/packs");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(data_sync::REMOVED_MARK), b"").unwrap();
    let after = plan(&new, &held, root.path());
    assert!(after.wanted.files.is_empty() && after.never_had.files.is_empty(), "the packs the person removed came back: {after:?}");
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

/// A desktop at v0.1600.8 whose folder holds `held` (path, bytes), the release it came with (the
/// running one) listing `own`, the new release v0.1600.9 listing `new`; the server also answers
/// `extra`. The data manifest of the release it came with is served only when `base_served` (no signed
/// manifest for it: many releases carry none, and the base needs none).
fn setup(tag: &str, held: &[(&str, &[u8])], own: &[(&str, &[u8])], new: &[(&str, &[u8])], extra: Vec<(&'static str, Vec<u8>)>, base_served: bool) -> Setup {
    let new_files: Vec<DataFile> = new.iter().map(|(p, b)| listed(p, b)).collect();
    let own_files: Vec<DataFile> = own.iter().map(|(p, b)| listed(p, b)).collect();
    let new_dm = data_manifest("0.1600.9", &new_files);
    let own_dm = data_manifest("0.1600.8", &own_files);
    let mut files = vec![(leak("/v0.1600.9/data-manifest-v0.1600.9.json".into()), new_dm.clone())];
    if base_served {
        files.push((leak("/v0.1600.8/data-manifest-v0.1600.8.json".into()), own_dm));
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
        releases: server.base.clone(),
        archive_urls: Vec::new(),
        archive_size: 0,
        root: root.path().to_path_buf(),
        updates: root.path().join("updates"),
        sources: vec![server.base.clone()],
        fetch_never_had: false,
        ask_above: u64::MAX,
    };
    let signed = serde_json::from_slice(&release_manifest("0.1600.9", &[("data-manifest-v0.1600.9.json", &new_dm)])).unwrap();
    Setup { job, signed, server, root }
}

fn nothing_held(_: &str) -> bool {
    false
}

fn move_in(s: &Setup) -> data_sync::Commit {
    data_sync::commit(&s.job.updates, s.root.path(), "0.1600.9", &data_sync::AtStart { held: &nothing_held, now: data_sync::now_secs(), desktop: true })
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
    assert_eq!(sync(&s.job, &s.signed, &mut |_| true), Synced::Staged { files: 1, kept: 0 });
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
    assert_eq!(sync(&s.job, &s.signed, &mut |_| true), Synced::Staged { files: 1, kept: 1 });
    assert_eq!(move_in(&s), data_sync::Commit::Moved { version: "0.1600.9".into(), files: 1 });
    assert_eq!(std::fs::read(s.root.path().join("data/a.json")).unwrap(), b"new words");
    let kept = s.root.path().join(data_sync::KEPT_EDITS_DIR).join("v0.1600.9").join("data/a.json");
    assert_eq!(std::fs::read(&kept).ok().as_deref(), Some(&b"my own words"[..]), "the person's copy is gone");
    let said = data_sync::take_kept(&s.job.updates);
    assert!(said.as_ref().is_some_and(|(n, folder)| *n == 1 && folder.contains(data_sync::KEPT_EDITS_DIR)), "the line is not told: {said:?}");
    assert_eq!(data_sync::take_kept(&s.job.updates), None, "said twice");
}

/// AN INSTALL WHOSE RELEASE HAS NO DATA MANIFEST STILL UPDATES ITS FILES, NOTHING REPLACED BLIND, AND
/// NEVER ASKS FOR IT AGAIN (2026-11-29, the critic's fifth look: the sync waited for that release's
/// manifest for ever, so such an install never got a data file again, and every download by itself
/// waited minutes): the release it came with has no data manifest (a 404), so the record stops asking;
/// the file it cannot account for is replaced with the person's copy kept; a second sync asks for the
/// base no more.
///
/// Seen red 2026-11-29 with a missing base asked for again: "the record still asks for the missing base".
#[test]
fn an_install_whose_release_has_no_data_manifest_settles_and_never_waits() {
    let s = setup(
        "desktop_blind",
        &[("data/a.json", b"my own words")],
        &[("data/a.json", b"old words")],
        &[("data/a.json", b"new words")],
        vec![(leak("/v0.1600.9/data/a.json".into()), b"new words".to_vec())],
        false,
    );
    let got = sync(&s.job, &s.signed, &mut |_| true);
    assert_eq!(got, Synced::Staged { files: 1, kept: 1 }, "an install whose release has no data manifest did not update its files: {got:?}");
    assert_eq!(data_sync::held_of(&s.job.updates).and_then(|h| h.base), None, "the record still asks for the missing base");
    assert_eq!(move_in(&s), data_sync::Commit::Moved { version: "0.1600.9".into(), files: 1 });
    assert_eq!(std::fs::read(s.root.path().join("data/a.json")).unwrap(), b"new words");
    let kept = s.root.path().join(data_sync::KEPT_EDITS_DIR).join("v0.1600.9").join("data/a.json");
    assert_eq!(std::fs::read(kept).ok().as_deref(), Some(&b"my own words"[..]), "the file nobody could account for was replaced blind");
    let _ = sync(&s.job, &s.signed, &mut |_| true);
    let asked = s.server.ranges_for("/v0.1600.8/data-manifest-v0.1600.8.json").len();
    assert_eq!(asked, 1, "the missing base was asked for again: {asked} requests");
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
    assert_eq!(got, Synced::Staged { files: 2, kept: 0 }, "the files did not come from the archive: {got:?}");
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
    assert_eq!(sync(&s.job, &s.signed, &mut |_| true), Synced::Staged { files: names.len(), kept: 0 });
    let one_by_one = s.server.seen.lock().unwrap().iter().filter(|(p, _)| p.contains("/data/many/")).count();
    assert_eq!(one_by_one, 0, "{one_by_one} files were asked for one by one");
}

/// ONE HOST'S BAD BYTES ARE THAT HOST FAILING, NEVER A REFUSAL OF THE RELEASE (2026-11-29, the critic's
/// fourth look: a mirror serving a valid gzip of the wrong tar blocked the program's update for good,
/// more power than being down): the raw file host's other bytes for a file, then a first archive's
/// other bytes, each send the sync on to the next host, and the good archive's files are staged; with
/// only bad hosts (an empty archive, an archive holding a link) nothing is staged and the files are
/// tried again later, never refused.
///
/// Seen red 2026-11-29 with a host's bad archive ending the archive route: "a bad host's bytes stopped
/// the sync: Skipped { ... }".
#[test]
fn one_hosts_bad_bytes_are_that_host_failing() {
    let good = tar_gz(&[("data/a.json", b"new words")], &[]);
    let bad = tar_gz(&[("data/a.json", b"new wordz")], &[]);
    let mut s = setup(
        "desktop_archive_bad",
        &[("data/a.json", b"old words")],
        &[("data/a.json", b"old words")],
        &[("data/a.json", b"new words")],
        vec![(leak("/v0.1600.9/data/a.json".into()), b"new wordz".to_vec()), (leak("/bad/data.tar.gz".into()), bad), (leak("/good/data.tar.gz".into()), good.clone())],
        true,
    );
    s.job.archive_urls = vec![format!("{}/bad/data.tar.gz", s.server.base), format!("{}/good/data.tar.gz", s.server.base)];
    s.job.archive_size = good.len() as u64 + 64;
    let got = sync(&s.job, &s.signed, &mut |_| true);
    assert_eq!(got, Synced::Staged { files: 1, kept: 0 }, "a bad host's bytes stopped the sync: {got:?}");
    assert_eq!(move_in(&s), data_sync::Commit::Moved { version: "0.1600.9".into(), files: 1 });
    assert_eq!(std::fs::read(s.root.path().join("data/a.json")).unwrap(), b"new words");

    for (tag, archive) in [("desktop_archive_empty", tar_gz(&[], &[])), ("desktop_archive_link", tar_gz(&[], &[("data/a.json", b'2')]))] {
        let mut s = setup(tag, &[("data/a.json", b"old words")], &[("data/a.json", b"old words")], &[("data/a.json", b"new words")], vec![(leak("/release/data.tar.gz".into()), archive.clone())], true);
        s.job.archive_urls = vec![format!("{}/release/data.tar.gz", s.server.base)];
        s.job.archive_size = archive.len() as u64;
        let got = sync(&s.job, &s.signed, &mut |_| true);
        assert!(matches!(&got, Synced::Skipped { again: true, .. }), "{tag}: only bad hosts did not leave the files to be tried again: {got:?}");
        assert!(data_sync::ready_of(&data_sync::staging_dir(&s.job.updates, &s.job.tag)).is_none());
        assert_eq!(std::fs::read(s.root.path().join("data/a.json")).unwrap(), b"old words");
    }
}

/// FILES THAT CANNOT COME NEVER HOLD THE PROGRAM BACK (2026-11-29, the critic's third look: a failed
/// data sync failed the whole download, so the security update never landed): neither the raw file
/// host nor any archive serves them, and the sync says so and lets the program update; the line then
/// says the files stayed as they were.
///
/// Seen red 2026-11-29 with a failed archive refusing the release: "files that cannot come held the
/// program back: Err(Refused(...))" (before 2026-11-29's fourth look a sync could refuse; it no longer
/// can).
#[test]
fn files_that_cannot_come_never_hold_the_program_back() {
    let s = setup("desktop_no_files", &[("data/a.json", b"old words")], &[("data/a.json", b"old words")], &[("data/a.json", b"new words")], vec![], true);
    let got = sync(&s.job, &s.signed, &mut |_| true);
    assert!(matches!(&got, Synced::Skipped { again: true, .. }), "files that cannot come held the program back: {got:?}");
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
    // A download it starts ends at the gate: no test asks the network.
    u.hold_gate = |_| hold::Read::Unreachable("a test asks nobody".into());
    u.dev_build = false;
    u.install_mode = mode;
    u.available_releases = vec![desktop_release(version)];
    u.evaluate_update();
    assert!(matches!(u.state, UpdateState::Available { .. }), "the release was not offered: {:?}", u.state);
    u
}

/// A desktop updater with `version` downloading and no download behind it, so all it hears is what the
/// test sends: a real one's own end comes on the same way back, before the test's or after (BUG-713).
fn downloading_desktop(version: &str, by_itself: bool) -> Updater {
    let mut u = offered_desktop(version, InstallMode::ByItself);
    u.state = UpdateState::Downloading { version: version.into(), progress: 0.4 };
    u.downloading_by_itself = by_itself;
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

/// A BOOT A SCRIPT STARTED TO CHECK AN EXE NEVER UPDATES BY ITSELF, AND A MOVED DATA FOLDER IS NO
/// DEVELOPER'S BUILD (2026-11-29, the critic's third and fourth looks): a rig and `just launch-bg` set
/// HUMANITY_NO_HANDOFF (every one does: rig-boot.test.js), and such a build counts as a developer's; so
/// does an exe under a source tree (a Cargo.toml above it); an installed copy with neither updates by
/// itself, also while this process's data folder is not one it may change (as in this test, run from a
/// source tree), which a data folder moved to another drive behind a link also is.
///
/// Seen red 2026-11-29 with the variable not asked: "a rig's boot would update itself"; and with the
/// data folder asked (this test runs from a source tree, whose data folder is not one to change): "an
/// installed copy whose data folder is a link was called a developer's build". What a linked data
/// folder does instead: a_linked_folder_inside_leaves_the_files_alone.
#[test]
fn a_boot_a_script_started_never_updates_by_itself() {
    let installed = humanity_core::test_temp::dir("installed_copy");
    let tree = humanity_core::test_temp::dir("source_tree");
    std::fs::write(tree.path().join("Cargo.toml"), b"[package]").unwrap();
    std::fs::create_dir_all(tree.path().join("target/release")).unwrap();
    assert!(never_by_itself(installed.path(), Some("1")), "a rig's boot would update itself");
    assert!(never_by_itself(&tree.path().join("target/release"), None), "a build in a source tree would update itself");
    assert!(!never_by_itself(installed.path(), None), "an installed copy was called a developer's build");
    assert!(!never_by_itself(installed.path(), Some("0")), "an installed copy never updates by itself");
}

/// THE DESKTOP'S DOWNLOAD BY ITSELF IS TRIED AGAIN WHEN THE CONNECTION STOPS IT, NEVER WHEN IT WAS
/// REFUSED: a stop by itself (a dropped connection, or the hold unreadable just before the swap, its
/// checked download kept) goes back to the offer and is tried again after the doubling wait, not
/// stopped with Try again; a refusal that is final for the release (its bytes not the signed ones, its
/// record not checking out or not listing the program, a swap that failed)
/// stops with its own words and is not tried again (2026-11-29, the critic's third look: those were
/// fetched whole again every few minutes, forever, under "the connection dropped").
///
/// Seen red 2026-11-29 with every stop tried again: "a final refusal (app_update.not_signed_release)
/// was tried again: Available { ... }". It said the same now and then on a busy machine until 2026-12-23
/// (BUG-713): it had started a real download, whose own end could come first.
#[test]
fn the_desktops_download_by_itself_is_tried_again_only_when_the_connection_stopped_it() {
    let v = "v0.1601.4";
    let mut u = downloading_desktop(v, true);
    u.tx.send(UpdateMsg::Failed("app_update.failed_download", "whether the project held this version back could not be read (timed out); the download is kept".into())).unwrap();
    u.poll();
    assert!(matches!(&u.state, UpdateState::Available { version, .. } if version == v), "the desktop's download by itself stopped with Try again: {:?}", u.state);
    assert!(u.next_network_check.is_some_and(|t| t > std::time::Instant::now() + std::time::Duration::from_secs(30)), "it would try again at once, not after the wait");

    for key in ["app_update.not_signed_release", "app_update.release_record_invalid", "app_update.release_not_listed", "app_update.swap_failed"] {
        let mut u = downloading_desktop(v, true);
        u.tx.send(UpdateMsg::Failed(key, "refused".into())).unwrap();
        u.poll();
        assert!(matches!(&u.state, UpdateState::Failed { key: k, .. } if *k == key), "a final refusal ({key}) was tried again: {:?}", u.state);
        assert!(!humanity_core::i18n::t(key).starts_with("app_update."), "{key} has no words");
    }
}

/// A CHECK THAT ANSWERS DURING A DOWNLOAD LEAVES IT ALONE (BUG-713): Check now, then Install on a version
/// in Settings while it still looks. The list it read is kept for later, a newer version on it starts no
/// second download into the same file, and a check that failed stops nothing.
///
/// Seen red 2026-12-23 on the answer taken as after any check: "the list came during a download".
#[test]
fn a_check_that_answers_during_a_download_leaves_it_alone() {
    let (asked, newer) = ("v0.1601.5", "v0.1601.6");
    let mut u = downloading_desktop(asked, false);
    let under_way = u.state.clone();
    u.tx.send(UpdateMsg::Releases(vec![desktop_release(newer), desktop_release(asked)])).unwrap();
    u.poll();
    assert_eq!(u.state, under_way, "the list came during a download");
    assert_eq!(u.available_releases.len(), 2, "the list it read was thrown away");
    u.tx.send(UpdateMsg::Error("no network".into())).unwrap();
    u.poll();
    assert_eq!(u.state, under_way, "a failed check came during a download");
}

/// `u`'s download of `version` ended with it in place, as download_and_apply ends one.
fn put_in_place(u: &mut Updater, version: &str) {
    u.in_place.set(Some(version.into()));
    u.tx.send(UpdateMsg::Applied(version.into())).unwrap();
    u.poll();
}

/// Poll `u` until its check has answered (10 seconds at most).
fn poll_the_check(u: &mut Updater) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while matches!(u.state, UpdateState::Checking) && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
        u.poll();
    }
    assert!(!matches!(u.state, UpdateState::Checking), "the check never answered");
}

/// A CHECK LEAVES AN UPDATE IN PLACE AS IT IS (BUG-713): the version put in place waits for the next
/// start; after Check now, with the network or without it, the line still says so, and the same version
/// is never downloaded a second time. So too when the timed check asks, after a version chosen in Settings
/// turned out to have no program for this computer.
///
/// Seen red 2026-12-23 with the version in place not remembered: "Check now forgot the update in place".
#[test]
fn a_check_leaves_an_update_in_place_as_it_is() {
    let v = "v0.1601.7";
    let mut u = downloading_desktop(v, true);
    put_in_place(&mut u, v);
    let in_place = UpdateState::Ready { version: v.into() };
    assert_eq!(u.state, in_place);

    u.feed = || Ok(vec![desktop_release("v0.1601.7"), desktop_release("v0.1578.0")]);
    u.check_now();
    poll_the_check(&mut u);
    assert_eq!(u.state, in_place, "Check now forgot the update in place");
    assert_eq!(u.available_releases.len(), 2, "Check now read no list");
    u.feed = || Err("no network".into());
    u.check_now();
    poll_the_check(&mut u);
    assert_eq!(u.state, in_place, "Check now without a network forgot the update in place");

    u.download_version("v0.0.1");
    assert!(matches!(u.state, UpdateState::Error(_)), "a version not on the list: {:?}", u.state);
    u.feed = || Ok(vec![desktop_release("v0.1601.7")]);
    u.check_interval = Some(std::time::Duration::ZERO);
    u.poll();
    poll_the_check(&mut u);
    assert_eq!(u.state, in_place, "the timed check forgot the update in place");
}

/// THE TIMED CHECK NEVER ASKS WHILE A VERSION IS ON ITS WAY (2026-12-23): offered, downloading, in place or
/// stopped, it stays as it is however long ago the last check was. One that was asking already when a
/// download started leaves it alone, like Check now (BUG-713).
///
/// Seen red 2026-12-23 with the timed check asking in every step: "the timed check asked during ...".
#[test]
fn the_timed_check_never_disturbs_a_version_on_its_way() {
    let v = "v0.1601.9";
    let offered = offered_desktop(v, InstallMode::AskFirst).state;
    let downloading = UpdateState::Downloading { version: v.into(), progress: 0.4 };
    let stopped = UpdateState::Failed { version: v.into(), key: "app_update.failed_download", detail: "no network".into() };
    for state in [offered, downloading.clone(), UpdateState::Ready { version: v.into() }, stopped] {
        let mut u = offered_desktop(v, InstallMode::AskFirst);
        u.check_interval = Some(std::time::Duration::ZERO);
        u.state = state.clone();
        u.poll();
        assert_eq!(u.state, state, "the timed check asked during {state:?}");
    }
    let mut u = offered_desktop(v, InstallMode::ByItself);
    // Answers only after the test has looked; what it says comes during the download and changes nothing.
    u.feed = || {
        std::thread::sleep(std::time::Duration::from_secs(2));
        Err("no network".into())
    };
    u.check_interval = Some(std::time::Duration::ZERO);
    u.state = UpdateState::UpToDate;
    u.poll();
    assert_eq!(u.state, UpdateState::Checking, "the timed check never asked");
    u.state = downloading.clone();
    u.tx.send(UpdateMsg::Releases(vec![desktop_release("v0.1602.0"), desktop_release(v)])).unwrap();
    u.poll();
    assert_eq!(u.state, downloading, "the timed check's answer came during a download");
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
    u.place = Place::whole(&exe);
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
    u.place = Place::whole(&exe);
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
    u.place = Place::whole(&exe);
    u.tx.send(holds_msg("0.1600.9", true)).unwrap();
    u.poll();
    assert_eq!(std::fs::read(&exe).unwrap(), b"v0.1600.8", "a hold read while the held version runs left it in place");
}

/// THE EXE A SWAP REPLACED IS KEPT UNTIL THE NEXT SWAP REPLACES IT (2026-11-29, the critic's third and
/// fourth looks: a start deleted it, then a clear hold read did, so a hold published later had nothing to
/// go back to): a start keeps it (and removes a held version put aside); neither a pending nor a clear
/// read of the running version's hold removes it, nor a read after a swap of this run. (The next swap
/// replacing it: the_signed_record_is_checked_before_the_program_downloads_and_a_refusal_is_final.)
///
/// Seen red 2026-11-29 against the start that deleted it: "a start removed the exe kept for a hold";
/// and with a release list removing it: "a pending read of the running version's hold removed the kept
/// exe".
#[test]
fn the_exe_a_swap_replaced_is_kept_until_the_next_swap() {
    let (_dir, exe) = swapped("kept_until_clear", b"v0.1600.9", b"v0.1600.8");
    std::fs::write(held_exe(&exe), b"a held version put aside").unwrap();
    Updater::cleanup_desktop_leftovers(&Place::whole(&exe));
    assert!(old_exe(&exe).exists(), "a start removed the exe kept for a hold");
    assert!(!held_exe(&exe).exists(), "a held version put aside was kept");

    let mut u = Updater::new("0.1600.9");
    u.target = UpdateTarget::Desktop;
    u.feed = no_releases;
    u.hold_reader = |listed| listed.into_iter().map(|(v, _, _)| (v, hold::Read::Unreachable("timed out".into()))).collect();
    let mut release = desktop_release("v0.1600.9");
    release.assets.push(ReleaseAsset { name: humanity_protocol::release_hold::HOLD_NAME.into(), browser_download_url: "https://example.invalid/h".into(), size: 1 });
    release.assets.push(ReleaseAsset { name: humanity_protocol::release_hold::HOLD_SIG_NAME.into(), browser_download_url: "https://example.invalid/s".into(), size: 1 });
    u.place = Place::whole(&exe);
    u.tx.send(UpdateMsg::Releases(vec![release])).unwrap();
    u.poll();
    assert!(old_exe(&exe).exists(), "a pending read of the running version's hold removed the kept exe");
    u.tx.send(holds_msg("0.1600.9", false)).unwrap();
    u.poll();
    assert!(old_exe(&exe).exists(), "a clear read removed the kept exe");
    u.tx.send(UpdateMsg::Releases(vec![desktop_release("v0.1600.9")])).unwrap();
    u.poll();
    assert!(old_exe(&exe).exists(), "a release list with no hold for the running version removed the kept exe");

    let (_dir, exe) = swapped("kept_this_run", b"v0.1600.9", b"v0.1600.8, running");
    let mut u = Updater::new("0.1600.8");
    u.target = UpdateTarget::Desktop;
    u.feed = no_releases;
    u.place = Place::whole(&exe);
    u.state = UpdateState::Downloading { version: "v0.1600.9".into(), progress: 1.0 };
    put_in_place(&mut u, "v0.1600.9");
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
        place: Place::whole(&exe),
        in_place: InPlace::default(),
        charging: None,
        files_must_come: false,
        gate: |_| hold::Read::NoHold,
        trial: None,
        current: "0.1600.8".into(),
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
    assert_eq!(std::fs::read(&d.job.place.exe).unwrap(), b"v0.1600.8", "other bytes were swapped in");
    let leftovers: Vec<_> = std::fs::read_dir(d.job.place.exe.parent().unwrap()).unwrap().flatten().map(|e| e.file_name()).filter(|n| n != "HumanityOS.exe" && n != "HumanityOS.exe.update.lock").collect();
    assert!(leftovers.is_empty(), "the refused bytes were kept: {leftovers:?}");

    let d = download("dl_signed", &p, Some(&p));
    download_and_apply(&d.job, &r).expect("the signed program goes in");
    assert_eq!(std::fs::read(&d.job.place.exe).unwrap(), p);
    assert_eq!(std::fs::read(old_exe(&d.job.place.exe)).ok().as_deref(), Some(&b"v0.1600.8"[..]), "the exe before it was not kept");
}

/// A SECOND UPDATE IN ONE RUN REPLACES THE ONE THAT WAITS, NOT THE PROGRAM RUNNING (BUG-714): with an
/// update in place for the next start, another version chosen in Settings goes in instead of it, and the
/// program running stays kept beside it, to go back to if a hold comes. (On Windows nobody can overwrite a
/// program that runs; the open file stands for it.)
///
/// Seen red 2026-12-23 with every swap taken for a run's first: on Windows "the second update of a run:
/// ...", elsewhere "the version running was thrown away for one that never started".
#[test]
fn a_second_update_in_one_run_replaces_the_one_that_waits() {
    let (waits, chosen) = (program(5), program(6));
    let d = download("dl_second", &chosen, Some(&chosen));
    let kept = old_exe(&d.job.place.exe);
    std::fs::write(&d.job.place.exe, &waits).unwrap();
    std::fs::write(&kept, b"v0.1600.7, running").unwrap();
    #[cfg(windows)]
    let _running = {
        use std::os::windows::fs::OpenOptionsExt;
        std::fs::OpenOptions::new().read(true).share_mode(1).open(&kept).unwrap()
    };
    d.job.in_place.set(Some("v0.1600.8".into()));
    let (r, _rx) = reply();
    let got = download_and_apply(&d.job, &r);
    assert!(got.is_ok(), "the second update of a run: {got:?}");
    assert!(std::fs::read(&d.job.place.exe).unwrap() == chosen, "the version chosen is not the one in place");
    assert_eq!(std::fs::read(&kept).unwrap().len(), 18, "the version running was thrown away for one that never started");

    let v = "v0.1601.8";
    let mut u = downloading_desktop(v, false);
    assert_eq!(u.desktop_download(v, false).unwrap().in_place.get(), None, "a run's first update");
    put_in_place(&mut u, v);
    assert_eq!(u.desktop_download(v, false).unwrap().in_place.get().as_deref(), Some(v), "a run's second does not know an update waits");
}

/// The part file of `d`'s download.
fn part_of(d: &Download) -> std::path::PathBuf {
    d.job.place.exe.parent().unwrap().join(format!("{}0.1600.9.part", desktop_part_prefix(&d.job.place)))
}

/// CHECK NOW KEEPS A DOWNLOAD HALF DONE (2026-12-23, asked by the orchestrator): pressed while it goes on,
/// it does nothing; pressed after it stopped, the version is offered again; and the next try asks only
/// for the half that is missing.
///
/// Seen red 2026-12-23 with Check now asking whatever the step: "Check now took the download under way
/// away"; and with a try starting its part over: "what was there was fetched again".
#[test]
fn check_now_keeps_a_download_half_done() {
    let (p, half) = (program(8), 600_000);
    let d = download("dl_half", &p, Some(&p));
    std::fs::write(part_of(&d), &p[..half]).unwrap();
    let mut u = downloading_desktop("v0.1600.9", true);
    u.place = d.job.place.clone();
    u.feed = || Ok(vec![desktop_release("v0.1600.9")]);
    let under_way = u.state.clone();
    u.check_now();
    assert_eq!(u.state, under_way, "Check now took the download under way away");

    u.tx.send(UpdateMsg::Failed("app_update.failed_download", "the connection dropped".into())).unwrap();
    u.poll();
    u.check_now();
    poll_the_check(&mut u);
    assert!(matches!(&u.state, UpdateState::Available { version, .. } if version == "v0.1600.9"), "a stopped download is not offered again: {:?}", u.state);
    assert!(std::fs::read(part_of(&d)).unwrap() == p[..half], "Check now changed the half there was");

    let (r, _rx) = reply();
    download_and_apply(&d.job, &r).expect("the rest comes in");
    assert_eq!(d.server.ranges_for(&format!("/v0.1600.9/{ASSET}")), vec![Some(format!("bytes={half}-"))], "what was there was fetched again");
    assert!(std::fs::read(&d.job.place.exe).unwrap() == p, "the whole program is not in place");
}

/// Wait until `cond` (20 seconds at most).
fn wait_until(what: &str, cond: impl Fn() -> bool) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !cond() {
        assert!(std::time::Instant::now() < until, "waited 20 s for {what}");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

/// Give `cond` up to a second: a test of two at once leaves the other its chance, and goes on when turns
/// keep it waiting.
fn give_a_chance(cond: impl Fn() -> bool) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(1);
    while !cond() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

/// The bytes [`slow_program`] sends the first download before it gives a second its chance to ask.
const FIRST: usize = 400_000;

/// A server of `body` that keeps the first download half done until a second asks (a second at most), and
/// counts who asks.
fn slow_program(body: Vec<u8>, asked: std::sync::Arc<std::sync::atomic::AtomicUsize>) -> String {
    use std::io::Read;
    use std::sync::atomic::Ordering::SeqCst;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            let (body, asked) = (body.clone(), asked.clone());
            std::thread::spawn(move || {
                let mut buf = vec![0u8; 8192];
                let n = s.read(&mut buf).unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]).to_lowercase();
                let from = request.lines().find_map(|l| l.strip_prefix("range: bytes=")?.strip_suffix('-')?.parse::<usize>().ok());
                let (first, len) = (asked.fetch_add(1, SeqCst) == 0, body.len());
                let _ = match from {
                    None => write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n"),
                    Some(from) => write!(s, "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {from}-{}/{len}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", len - 1, len - from),
                };
                let mut at = from.unwrap_or(0);
                if first {
                    let _ = s.write_all(&body[at..FIRST]);
                    at = FIRST;
                    give_a_chance(|| asked.load(SeqCst) > 1);
                }
                let _ = s.write_all(&body[at..]);
            });
        }
    });
    base
}

/// TWO DOWNLOADS OF ONE VERSION TAKE TURNS (BUG-715): the second waits for the first to be over, so
/// nothing is written into its file, and then finds the version in place, with nothing fetched again.
///
/// Seen red 2026-12-23 with no turns: "the program was asked for 2 times". (On the updater as it was, a
/// damaged program went in: each download was sent the right bytes and found its own hash right.)
#[test]
fn two_downloads_of_one_version_take_turns() {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    let p = program(7);
    let mut d = download("dl_two", &p, Some(&p));
    let asked = std::sync::Arc::new(AtomicUsize::new(0));
    d.job.urls = vec![format!("{}/{ASSET}", slow_program(p.clone(), asked.clone()))];
    std::thread::scope(|s| {
        let first = s.spawn(|| download_and_apply(&d.job, &reply().0));
        wait_until("the first download to write", || std::fs::metadata(part_of(&d)).is_ok_and(|m| m.len() > 0));
        let second = download_and_apply(&d.job, &reply().0);
        let first = first.join().unwrap();
        assert_eq!(asked.load(SeqCst), 1, "the program was asked for {} times ({first:?}, {second:?})", asked.load(SeqCst));
        assert!(first.is_ok() && second.is_ok(), "{first:?}, {second:?}");
    });
    assert!(std::fs::read(&d.job.place.exe).unwrap() == p, "a damaged program was put in place");
    assert_eq!(std::fs::read(old_exe(&d.job.place.exe)).unwrap(), b"v0.1600.8", "the version running was not kept");
}

/// What the two downloads of [`two_versions_at_once_each_go_in_as_themselves`] have come to.
static NINE_READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static TEN_READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static HOLD_READS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// The hold's answer, read as a download starts and once more right before its program goes in: that
/// second time v0.1600.9's gives v0.1600.10's its chance to be as far.
fn in_step(version: &str) -> hold::Read {
    use std::sync::atomic::Ordering::SeqCst;
    let reads = {
        let mut all = HOLD_READS.lock().unwrap();
        all.push(version.to_string());
        all.iter().filter(|v| *v == version).count()
    };
    if reads == 2 && version.ends_with(".10") {
        TEN_READY.store(true, SeqCst);
    } else if reads == 2 {
        NINE_READY.store(true, SeqCst);
        give_a_chance(|| TEN_READY.load(SeqCst));
    }
    hold::Read::NoHold
}

/// TWO VERSIONS AT ONCE EACH GO IN AS THEMSELVES (BUG-715): each has a file of its own and takes its turn,
/// so the program in place is the one its download says, and the version running stays kept through both.
///
/// Seen red 2026-12-23 with no turns: "the version that went in last is not in place" (v0.1600.9 was); and
/// with every swap taken for a run's first: "the version running was not kept". (On the updater as it was,
/// both named HumanityOS.exe.update before they went in, v0.1600.9's download said that it went in while
/// v0.1600.10 stood in its place.)
#[test]
fn two_versions_at_once_each_go_in_as_themselves() {
    use std::sync::atomic::Ordering::SeqCst;
    let (nine, ten) = (program(9), program(10));
    let mut a = download("dl_nine", &nine, Some(&nine));
    let mut b = download("dl_ten", &ten, Some(&ten));
    let (pubs, sign) = keys();
    let record = release_manifest("0.1600.10", &[(ASSET, &ten)]);
    let at = |name: &str| leak(format!("/v0.1600.10/{name}"));
    let server = serve(vec![(at(ASSET), ten.clone()), (at("release-manifest.json"), record.clone()), (at("release-manifest.json.sig.json"), sign(&record))], Mode::Ranges);
    b.job.version = "v0.1600.10".into();
    b.job.urls = vec![format!("{}/v0.1600.10/{ASSET}", server.base)];
    b.job.manifest_url = Some(format!("{}/v0.1600.10/release-manifest.json", server.base));
    b.job.sig_url = Some(format!("{}/v0.1600.10/release-manifest.json.sig.json", server.base));
    b.job.keys = pubs;
    // One copy of the app: the same program to replace, and the same knowledge of what is in place.
    b.job.place = a.job.place.clone();
    b.job.in_place = a.job.in_place.clone();
    (a.job.gate, b.job.gate) = (in_step, in_step);
    let exe = a.job.place.exe.clone();
    let named = |bytes: &[u8]| if bytes == nine { "v0.1600.9" } else if bytes == ten { "v0.1600.10" } else { "neither" };
    std::thread::scope(|s| {
        let first = s.spawn(|| (download_and_apply(&a.job, &reply().0), a.job.in_place.get()));
        wait_until("v0.1600.9 to be checked", || NINE_READY.load(SeqCst));
        let second = download_and_apply(&b.job, &reply().0);
        let (first, said) = first.join().unwrap();
        assert!(first.is_ok() && second.is_ok(), "{first:?}, {second:?}");
        assert!(said.is_some());
    });
    assert_eq!(named(&std::fs::read(&exe).unwrap()), "v0.1600.10", "the version that went in last is not in place");
    assert_eq!(std::fs::read(old_exe(&exe)).unwrap(), b"v0.1600.8", "the version running was not kept");
}

thread_local! {
    /// What [`meddle`] does to a finished file, and how many times the hold was read.
    static MEDDLE: std::cell::RefCell<Option<(std::path::PathBuf, bool)>> = const { std::cell::RefCell::new(None) };
    static READS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The hold's answer; the second time, right before the program goes in, something else has written into
/// the finished file: a byte changed, or bytes added.
fn meddle(_version: &str) -> hold::Read {
    READS.set(READS.get() + 1);
    if READS.get() == 2 {
        if let Some((file, add)) = MEDDLE.take() {
            let mut bytes = std::fs::read(&file).unwrap();
            if add {
                bytes.extend_from_slice(b"something else");
            } else {
                bytes[700_000] ^= 1;
            }
            std::fs::write(&file, bytes).unwrap();
        }
    }
    hold::Read::NoHold
}

/// THE CHECK THAT COUNTS IS OF THE FINISHED FILE, THE LAST THING BEFORE IT GOES IN (BUG-715), for every way
/// in: a fresh download, one carried on from its part, and a part that was whole already. One that is not
/// the signed program, by a byte or by its size, is deleted, never put in place, and the next try fetches
/// it whole.
///
/// Seen red 2026-12-23 with no check after the hold's last read: "fresh: other bytes went in".
#[test]
fn a_finished_file_that_changed_never_goes_in() {
    let p = program(11);
    for (way, there) in [("fresh", 0), ("carried on", 500_000), ("whole already", p.len())] {
        for add in [false, true] {
            let mut d = download("dl_meddled", &p, Some(&p));
            let part = part_of(&d);
            if there > 0 {
                std::fs::write(&part, &p[..there]).unwrap();
            }
            d.job.gate = meddle;
            READS.set(0);
            MEDDLE.set(Some((part.clone(), add)));
            let got = download_and_apply(&d.job, &reply().0);
            assert_eq!(std::fs::read(&d.job.place.exe).unwrap(), b"v0.1600.8", "{way}: other bytes went in: {got:?}");
            assert!(matches!(&got, Err(f) if f.key == "app_update.failed_download"), "{way}: not tried again: {got:?}");
            assert!(!part.exists(), "{way}: the file that changed was kept");
            download_and_apply(&d.job, &reply().0).unwrap_or_else(|e| panic!("{way}: the next try: {e:?}"));
            assert!(std::fs::read(&d.job.place.exe).unwrap() == p, "{way}: the next try did not put the program in");
        }
    }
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
    assert_eq!(std::fs::read(&d.job.place.exe).unwrap(), b"v0.1600.8");
    let part = d.job.place.exe.parent().unwrap().join(format!("{}0.1600.9.part", desktop_part_prefix(&d.job.place)));
    assert!(part.exists(), "the part was not kept for the next try");
}

/// The signed manifest, its signature and the data manifest of release `version` listing `files`, as
/// the release host serves them (`/v<version>/...`).
fn release_files(version: &str, files: &[(&str, &[u8])], sign: &impl Fn(&[u8]) -> Vec<u8>) -> Vec<(&'static str, Vec<u8>)> {
    let listed_files: Vec<DataFile> = files.iter().map(|(p, b)| listed(p, b)).collect();
    let dm = data_manifest(version, &listed_files);
    let rm = release_manifest(version, &[(leak(format!("data-manifest-v{version}.json")), &dm)]);
    vec![
        (leak(format!("/v{version}/release-manifest.json")), rm.clone()),
        (leak(format!("/v{version}/release-manifest.json.sig.json")), sign(&rm)),
        (leak(format!("/v{version}/data-manifest-v{version}.json")), dm),
    ]
}

/// A SKIPPED SYNC IS CAUGHT UP AT THE NEXT UPDATE: THE PLAN FOLLOWS WHAT THE FOLDER HOLDS, NOT THE
/// RUNNING RELEASE (2026-11-29, the critic's fourth look): the folder holds v0.1600.7's files (its
/// record says so) while v0.1600.8 runs, because the update to v0.1600.8 installed its program without
/// its files; v0.1600.9 does not change f.json from v0.1600.8, so planned against the running release
/// it was never touched again. Planned against the record, it is fetched (untouched, not "your edit"),
/// moved in, and the record then names v0.1600.9's copy.
///
/// Seen red 2026-11-29 with the record's release ignored (the running one taken): "the file v0.1600.8
/// skipped was never caught up: Staged { files: 0, kept: 0 }".
#[test]
fn a_skipped_sync_is_caught_up_at_the_next_update() {
    let (_, sign) = keys();
    let (a, x) = (b"the words of v0.1600.7".to_vec(), b"the words of v0.1600.8 and v0.1600.9".to_vec());
    let mut files = release_files("0.1600.7", &[("data/f.json", &a)], &sign);
    files.extend(release_files("0.1600.8", &[("data/f.json", &x)], &sign));
    files.extend(release_files("0.1600.9", &[("data/f.json", &x)], &sign));
    files.push((leak("/v0.1600.9/data/f.json".into()), x.clone()));
    let server = serve(files, Mode::Ranges);
    let root = humanity_core::test_temp::dir("desktop_caught_up");
    std::fs::create_dir_all(root.path().join("data")).unwrap();
    std::fs::write(root.path().join("data/f.json"), &a).unwrap();
    let updates = root.path().join("updates");
    data_sync::write_held(&updates, &Held { base: Some("0.1600.7".into()), ..Default::default() }).unwrap();
    let job = Job {
        tag: "v0.1600.9".into(),
        running: "0.1600.8".into(),
        data_manifest_url: Some(format!("{}/v0.1600.9/data-manifest-v0.1600.9.json", server.base)),
        releases: server.base.clone(),
        archive_urls: Vec::new(),
        archive_size: 0,
        root: root.path().to_path_buf(),
        updates: updates.clone(),
        sources: vec![server.base.clone()],
        fetch_never_had: false,
        ask_above: u64::MAX,
    };
    let dm = data_manifest("0.1600.9", &[listed("data/f.json", &x)]);
    let signed = serde_json::from_slice(&release_manifest("0.1600.9", &[("data-manifest-v0.1600.9.json", &dm)])).unwrap();
    let got = sync(&job, &signed, &mut |_| true);
    assert_eq!(got, Synced::Staged { files: 1, kept: 0 }, "the file v0.1600.8 skipped was never caught up: {got:?}");
    let moved = data_sync::commit(&updates, root.path(), "0.1600.9", &data_sync::AtStart { held: &nothing_held, now: data_sync::now_secs(), desktop: true });
    assert_eq!(moved, data_sync::Commit::Moved { version: "0.1600.9".into(), files: 1 });
    assert_eq!(std::fs::read(root.path().join("data/f.json")).unwrap(), x);
    let held = data_sync::held_of(&updates).expect("a record");
    assert_eq!((held.base, held.files.get("data/f.json").cloned()), (None, Some(sha256_hex(&x))), "the record does not name what the folder now holds");
}

/// FILES THAT COULD NOT COME ARE TRIED AGAIN BY A DOWNLOAD BY ITSELF (2026-11-29, the critic's fourth
/// look: one failed request installed the program without its files): with tries left, the download
/// stops before the program, to be tried again like a dropped connection; with none left (or asked for
/// by the person), the program goes in and the line is told its files stayed.
///
/// Seen red 2026-11-29 with the tries not asked: "a download by itself installed the program without
/// its files: Ok(())"; and with the try counted only in memory: "the try was not counted where the next
/// start sees it" (the fifth look).
#[test]
fn files_that_could_not_come_are_tried_again_by_a_download_by_itself() {
    let (pubs, sign) = keys();
    let p = program(4);
    let dm = data_manifest("0.1600.9", &[listed("data/a.json", b"new words")]);
    let manifest = release_manifest("0.1600.9", &[(ASSET, &p), ("data-manifest-v0.1600.9.json", &dm)]);
    // The data manifest is not served: the files cannot come.
    let server = serve(
        vec![(leak(format!("/v0.1600.9/{ASSET}")), p.clone()), (leak("/v0.1600.9/release-manifest.json".into()), manifest.clone()), (leak("/v0.1600.9/release-manifest.json.sig.json".into()), sign(&manifest))],
        Mode::Ranges,
    );
    for must in [true, false] {
        let dir = humanity_core::test_temp::dir("dl_files_again");
        let exe = dir.path().join("HumanityOS.exe");
        std::fs::write(&exe, b"v0.1600.8").unwrap();
        let job = DesktopDownload {
            version: "v0.1600.9".into(),
            asset_name: ASSET.into(),
            urls: vec![format!("{}/v0.1600.9/{ASSET}", server.base)],
            size: p.len() as u64,
            manifest_url: Some(format!("{}/v0.1600.9/release-manifest.json", server.base)),
            sig_url: Some(format!("{}/v0.1600.9/release-manifest.json.sig.json", server.base)),
            keys: pubs.clone(),
            place: Place::whole(&exe),
            in_place: InPlace::default(),
            charging: None,
            files_must_come: must,
            gate: |_| hold::Read::NoHold,
            trial: None,
            current: "0.1600.8".into(),
            notes: NotesJob::default(),
            files: Some(Job {
                tag: "v0.1600.9".into(),
                running: "0.1600.8".into(),
                data_manifest_url: Some(format!("{}/v0.1600.9/data-manifest-v0.1600.9.json", server.base)),
                releases: server.base.clone(),
                archive_urls: Vec::new(),
                archive_size: 0,
                root: dir.path().to_path_buf(),
                updates: dir.path().join("updates"),
                sources: vec![server.base.clone()],
                fetch_never_had: false,
                ask_above: u64::MAX,
            }),
        };
        let (r, rx) = reply();
        let got = download_and_apply(&job, &r);
        if must {
            assert!(matches!(&got, Err(f) if f.key == "app_update.failed_download"), "a download by itself installed the program without its files: {got:?}");
            assert_eq!(std::fs::read(&exe).unwrap(), b"v0.1600.8", "the program went in");
            assert_eq!(files_tries(&dir.path().join("updates"), "v0.1600.9"), 1, "the try was not counted where the next start sees it");
        } else {
            assert!(got.is_ok(), "with no tries left the program did not go in: {got:?}");
            assert_eq!(std::fs::read(&exe).unwrap(), p);
            assert!(rx.try_iter().any(|m| matches!(m, UpdateMsg::FilesSkipped(..))), "the line was not told the files stayed");
        }
    }
}

/// An uncompressed tar of entries given as (header, body).
fn tar_of(entries: &[([u8; 512], Vec<u8>)]) -> Vec<u8> {
    let mut tar = Vec::new();
    for (h, body) in entries {
        tar.extend(h);
        tar.extend(body);
        pad(&mut tar);
    }
    tar.extend([0u8; 1024]);
    tar
}

/// AN ARCHIVE NAME ENTRY PAST ITS LIMIT IS REFUSED UNREAD (2026-11-29, the critic's fourth look: a GNU
/// long name or pax header was read whole with no limit, and a hostile host's entry of gigabytes, which
/// gzips about a thousand to one, ended the app): an `L` and an `x` entry claiming 100 MiB are refused
/// before their bodies are read (only a few bytes follow them here, so a read would take those and end).
///
/// Seen red 2026-11-29 with no limit: "a 100 MiB name entry was read: Ok(())".
#[test]
fn an_archive_name_entry_past_its_limit_is_refused_unread() {
    for kind in [b'L', b'x'] {
        let mut tar = tar_header("././@LongLink", 100 * 1024 * 1024, kind).to_vec();
        tar.extend([b'a'; 512]);
        let got = for_each_entry(&mut &tar[..], &mut |_, _, _| Ok(true));
        assert!(matches!(&got, Err(ArchiveError::Failed(e)) if e.contains("KiB")), "a 100 MiB name entry was read: {got:?}");
    }
}

/// AN ARCHIVE NAME ENTRY THAT IS NOT UTF-8 IS REFUSED, NEVER READ LOSSILY (the same look: a lossy copy
/// tripled invalid bytes): an `L` and an `x` entry of bytes that are not UTF-8 refuse the archive.
///
/// Seen red 2026-11-29 with the names read lossily: "a name entry that is not UTF-8 was taken: Ok(())".
#[test]
fn an_archive_name_entry_that_is_not_utf8_is_refused() {
    let mut pax = b"22 path=data/".to_vec();
    pax.extend([0xFF, 0xFE]);
    pax.extend(b".json\n");
    for (kind, body) in [(b'L', vec![0xFFu8; 12]), (b'x', pax)] {
        let tar = tar_of(&[(tar_header("././@LongLink", body.len() as u64, kind), body), (tar_header("data/a.json", 0, b'0'), Vec::new())]);
        let got = for_each_entry(&mut &tar[..], &mut |_, _, _| Ok(true));
        assert!(matches!(&got, Err(ArchiveError::Failed(e)) if e.contains("UTF-8")), "a name entry that is not UTF-8 was taken: {got:?}");
    }
}

/// A STOP ON THE ARCHIVE ROUTE STOPS EVERY HOST, AND IS ASKED WHILE FILES ARE READ PAST (2026-11-29,
/// the critic's fourth look: "Only while charging" was asked only when a wanted file finished, so
/// hundreds of megabytes read past came down unasked, and a stop on one host sent the download on to
/// the next): the archive's first 3 MB are a file no update wants, of bytes gzip cannot shrink (it is
/// the bytes that come down that are counted); the second ask, a megabyte in, says stop, and the sync
/// stops there, the second host never asked.
///
/// Seen red 2026-11-29 against the archive asked only per wanted file: "the archive route went on after
/// a stop: Staged { ... }".
#[test]
fn a_stop_on_the_archive_route_stops_every_host() {
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let big: Vec<u8> = (0..3_000_000)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 24) as u8
        })
        .collect();
    let archive = tar_gz(&[("data/unwanted.bin", &big), ("data/a.json", b"new words")], &[]);
    let mut s = setup(
        "desktop_archive_stop",
        &[("data/a.json", b"old words")],
        &[("data/a.json", b"old words")],
        &[("data/a.json", b"new words")],
        vec![(leak("/one/data.tar.gz".into()), archive.clone()), (leak("/two/data.tar.gz".into()), archive.clone())],
        true,
    );
    s.job.archive_urls = vec![format!("{}/one/data.tar.gz", s.server.base), format!("{}/two/data.tar.gz", s.server.base)];
    s.job.archive_size = archive.len() as u64;
    let mut asked = 0;
    let got = sync(&s.job, &s.signed, &mut |_| {
        asked += 1;
        asked < 2
    });
    assert_eq!(got, Synced::Skipped { why: fetch::STOPPED.to_string(), again: true }, "the archive route went on after a stop: {got:?}");
    assert!(s.server.ranges_for("/two/data.tar.gz").is_empty(), "a stop on one host sent the download on to the next");
}

/// THE TRIES FOR A RELEASE'S FILES ARE COUNTED ACROSS STARTS, PER RELEASE (2026-11-29, the critic's fifth
/// look): two tries of v0.1600.9 count two, as a new start would read them; another release counts
/// from nothing.
#[test]
fn the_tries_for_a_releases_files_are_counted_across_starts() {
    let dir = humanity_core::test_temp::dir("files_tries");
    let updates = dir.path().join("updates");
    assert_eq!(files_tries(&updates, "v0.1600.9"), 0);
    note_files_try(&updates, "v0.1600.9");
    note_files_try(&updates, "0.1600.9");
    assert_eq!(files_tries(&updates, "v0.1600.9"), 2);
    assert_eq!(files_tries(&updates, "v0.1601.0"), 0, "another release's tries were counted");
}

/// NO SYNC PLANS WHILE A HELD VERSION'S FILES ARE STILL GOING BACK (2026-11-29, the critic's fifth look:
/// a later version planned against a folder half put back): with the put-back mark pending, the sync
/// stages nothing and is tried again later.
///
/// Seen red 2026-11-29 without the check: "a sync planned against a folder half put back: Staged { ... }".
#[test]
fn no_sync_plans_while_a_held_versions_files_go_back() {
    let s = setup("desktop_put_back_pending", &[("data/a.json", b"old words")], &[("data/a.json", b"old words")], &[("data/a.json", b"new words")], vec![(leak("/v0.1600.9/data/a.json".into()), b"new words".to_vec())], true);
    data_sync::mark_put_back(&s.job.updates, "0.1600.5");
    let got = sync(&s.job, &s.signed, &mut |_| true);
    assert!(matches!(&got, Synced::Skipped { again: true, .. }), "a sync planned against a folder half put back: {got:?}");
}

/// Make `link` a junction (Windows; a symlink elsewhere) to the folder `target`.
fn link_dir(link: &std::path::Path, target: &std::path::Path) {
    #[cfg(windows)]
    {
        let out = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(link).arg(target).output().expect("run mklink");
        assert!(out.status.success(), "mklink /J failed: {}", String::from_utf8_lossy(&out.stderr));
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).expect("make the link");
}

/// A LINKED FOLDER INSIDE THE DATA OR ASSETS FOLDER LEAVES THE FILES ALONE, AND THE LINE SAYS SO
/// (2026-11-29, the critic's fifth look: only the data folder itself was asked, so files were staged
/// and every start's move was refused at the link, in silence): a folder inside data/, assets/ itself,
/// or a folder inside assets/, as a link, leaves no updates folder (nothing staged); a plain layout has
/// one; and a desktop with its files left alone is told so on the line when its program is in.
///
/// Seen red 2026-11-29 with only the data folder asked: "a linked folder inside data/ still got an
/// updates folder".
#[test]
fn a_linked_folder_inside_leaves_the_files_alone() {
    for (tag, linked) in [("linked_data_sub", "data/maps"), ("linked_assets", "assets"), ("linked_assets_sub", "assets/models")] {
        let dir = humanity_core::test_temp::dir(tag);
        let elsewhere = dir.path().join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::create_dir_all(dir.path().join("data")).unwrap();
        let place = linked.split('/').fold(dir.path().to_path_buf(), |p, part| p.join(part));
        std::fs::create_dir_all(place.parent().unwrap()).unwrap();
        link_dir(&place, &elsewhere);
        assert_eq!(updates_folder_for(&dir.path().join("data")), None, "{tag}: a linked folder inside data/ still got an updates folder");
    }
    let plain = humanity_core::test_temp::dir("linked_none");
    std::fs::create_dir_all(plain.path().join("data/maps")).unwrap();
    std::fs::create_dir_all(plain.path().join("assets/models")).unwrap();
    assert_eq!(updates_folder_for(&plain.path().join("data")), Some(plain.path().join("updates")));

    let mut u = Updater::new("0.1600.8");
    u.target = UpdateTarget::Desktop;
    u.files_left_alone = true;
    u.state = UpdateState::Downloading { version: "v0.1600.9".into(), progress: 1.0 };
    u.tx.send(UpdateMsg::Applied("v0.1600.9".into())).unwrap();
    u.poll();
    assert_eq!(u.note_shown().map(|(k, _)| k), Some("app_update.ready_desktop_files_left_alone"), "the line does not say the files are left alone");
}

/// A LARGE SET OF FILES THE INSTALL NEVER HAD WAITS FOR THE PERSON'S YES, AND NOTHING ELSE DOES (the
/// operator, 2026-11-29: "Sure, Let's go with 2."): the install's own release listed big.bin, the folder
/// never had it, and with the limit under its size the sync stages the release's other change and
/// notes big.bin as left out, with its size; once the person said yes, or under a limit above its size,
/// it comes like any other file and nothing is noted left out.
///
/// Seen red 2026-11-29 with the limit not asked: "the files the install never had came without a yes:
/// Staged { files: 2, kept: 0 }".
#[test]
fn a_large_set_the_install_never_had_waits_for_a_yes() {
    let big = crate::updater::test_server::sample(64);
    let files = vec![(leak("/v0.1600.9/data/a.json".into()), b"new words".to_vec()), (leak("/v0.1600.9/data/big.bin".into()), big.clone())];
    let mut s = setup("desktop_left_out", &[("data/a.json", b"old words")], &[("data/a.json", b"old words"), ("data/big.bin", &big)], &[("data/a.json", b"new words"), ("data/big.bin", &big)], files, true);
    s.job.ask_above = 10;
    let got = sync(&s.job, &s.signed, &mut |_| true);
    assert_eq!(got, Synced::Staged { files: 1, kept: 0 }, "the files the install never had came without a yes: {got:?}");
    assert_eq!(left_out_of(&s.job.updates), Some(LeftOut { version: "0.1600.9".into(), files: 1, bytes: 64 }), "what was left out is not noted with its size");
    for (fetch, above) in [(true, 10), (false, 1000)] {
        s.job.fetch_never_had = fetch;
        s.job.ask_above = above;
        let got = sync(&s.job, &s.signed, &mut |_| true);
        assert_eq!(got, Synced::Staged { files: 2, kept: 0 }, "with a yes ({fetch}) or a limit above their size ({above}) the files did not come: {got:?}");
        assert_eq!(left_out_of(&s.job.updates), None, "a set no longer left out is still noted");
    }
}

/// THE PROGRAM IS NEVER HELD BEHIND THE QUESTION (the operator, 2026-11-29): a download whose release would
/// bring a large set the install never had puts the program in place all the same, and tells the line
/// what it left out.
///
/// Seen red 2026-11-29 with the line not told: "the line was not told what was left out".
#[test]
fn the_program_is_never_held_behind_the_question() {
    let (pubs, sign) = keys();
    let p = program(5);
    let big = crate::updater::test_server::sample(64);
    let dm = data_manifest("0.1600.9", &[listed("data/big.bin", &big)]);
    let base = data_manifest("0.1600.8", &[listed("data/big.bin", &big)]);
    let manifest = release_manifest("0.1600.9", &[(ASSET, &p), ("data-manifest-v0.1600.9.json", &dm)]);
    let server = serve(
        vec![
            (leak(format!("/v0.1600.9/{ASSET}")), p.clone()),
            (leak("/v0.1600.9/release-manifest.json".into()), manifest.clone()),
            (leak("/v0.1600.9/release-manifest.json.sig.json".into()), sign(&manifest)),
            (leak("/v0.1600.9/data-manifest-v0.1600.9.json".into()), dm),
            (leak("/v0.1600.8/data-manifest-v0.1600.8.json".into()), base),
        ],
        Mode::Ranges,
    );
    let dir = humanity_core::test_temp::dir("dl_left_out");
    let exe = dir.path().join("HumanityOS.exe");
    std::fs::write(&exe, b"v0.1600.8").unwrap();
    let job = DesktopDownload {
        version: "v0.1600.9".into(),
        asset_name: ASSET.into(),
        urls: vec![format!("{}/v0.1600.9/{ASSET}", server.base)],
        size: p.len() as u64,
        manifest_url: Some(format!("{}/v0.1600.9/release-manifest.json", server.base)),
        sig_url: Some(format!("{}/v0.1600.9/release-manifest.json.sig.json", server.base)),
        keys: pubs,
        place: Place::whole(&exe),
        in_place: InPlace::default(),
        charging: None,
        files_must_come: true,
        gate: |_| hold::Read::NoHold,
        trial: None,
        current: "0.1600.8".into(),
        notes: NotesJob::default(),
        files: Some(Job {
            tag: "v0.1600.9".into(),
            running: "0.1600.8".into(),
            data_manifest_url: Some(format!("{}/v0.1600.9/data-manifest-v0.1600.9.json", server.base)),
            releases: server.base.clone(),
            archive_urls: Vec::new(),
            archive_size: 0,
            root: dir.path().to_path_buf(),
            updates: dir.path().join("updates"),
            sources: vec![server.base.clone()],
            fetch_never_had: false,
            ask_above: 10,
        }),
    };
    let (r, rx) = reply();
    let got = download_and_apply(&job, &r);
    assert!(got.is_ok(), "the program was held behind the question: {got:?}");
    assert_eq!(std::fs::read(&exe).unwrap(), p, "the program did not go in");
    assert!(rx.try_iter().any(|m| matches!(m, UpdateMsg::LeftOut(ref lo) if lo.bytes == 64)), "the line was not told what was left out");
}

/// THE FILES LEFT OUT COME WHEN THE PERSON SAYS YES (the operator, 2026-11-29): the download of them reads
/// the release's signed record, checks it, and stages the files the install never had for the release's
/// program, and the note of what was left out goes.
///
/// Seen red 2026-11-29 with the yes not passed on: "the files left out were not staged".
#[test]
fn the_files_left_out_come_when_the_person_says_yes() {
    let (pubs, sign) = keys();
    let big = crate::updater::test_server::sample(64);
    let dm = data_manifest("0.1600.9", &[listed("data/big.bin", &big)]);
    let base = data_manifest("0.1600.8", &[listed("data/big.bin", &big)]);
    let manifest = release_manifest("0.1600.9", &[("data-manifest-v0.1600.9.json", &dm)]);
    let server = serve(
        vec![
            (leak("/v0.1600.9/release-manifest.json".into()), manifest.clone()),
            (leak("/v0.1600.9/release-manifest.json.sig.json".into()), sign(&manifest)),
            (leak("/v0.1600.9/data-manifest-v0.1600.9.json".into()), dm),
            (leak("/v0.1600.8/data-manifest-v0.1600.8.json".into()), base),
            (leak("/v0.1600.9/data/big.bin".into()), big.clone()),
        ],
        Mode::Ranges,
    );
    let dir = humanity_core::test_temp::dir("left_out_yes");
    let updates = dir.path().join("updates");
    std::fs::create_dir_all(&updates).unwrap();
    std::fs::write(updates.join(LEFT_OUT_NAME), br#"{"version":"0.1600.9","files":1,"bytes":64}"#).unwrap();
    let job = Job {
        tag: "v0.1600.9".into(),
        running: "0.1600.8".into(),
        data_manifest_url: Some(format!("{}/v0.1600.9/data-manifest-v0.1600.9.json", server.base)),
        releases: server.base.clone(),
        archive_urls: Vec::new(),
        archive_size: 0,
        root: dir.path().to_path_buf(),
        updates: updates.clone(),
        sources: vec![server.base.clone()],
        fetch_never_had: true,
        ask_above: 10,
    };
    let (r, _rx) = reply();
    let got = left_out_download(&job, &format!("{}/v0.1600.9/release-manifest.json", server.base), &format!("{}/v0.1600.9/release-manifest.json.sig.json", server.base), &pubs, &r);
    assert_eq!(got, Ok(()));
    let staged = data_sync::staging_dir(&updates, "v0.1600.9").join(data_sync::FILES_DIR).join("data/big.bin");
    assert_eq!(std::fs::read(&staged).ok(), Some(big), "the files left out were not staged");
    assert_eq!(left_out_of(&updates), None, "the note of what was left out stayed");
}

/// THE LINE ASKS ONCE, NOT NOW IS KEPT, A NEWER RELEASE ASKS AGAIN, SETTINGS ALWAYS OFFERS (the operator,
/// 2026-11-29): told what an update left out, the line offers it; Not now is kept with the settings and
/// the line stops asking; a newer release's set asks again; Settings still has it after Not now; Download
/// keeps a yes, so every later update fetches such files like any other.
///
/// Seen red 2026-11-29 with Not now not kept: "the line still asked after Not now".
#[test]
fn the_line_asks_once_for_the_files_left_out() {
    let mut u = Updater::new("0.1600.9");
    u.target = UpdateTarget::Desktop;
    let lo = |v: &str| LeftOut { version: v.into(), files: 4120, bytes: 557 * 1024 * 1024 };
    u.tx.send(UpdateMsg::LeftOut(lo("0.1600.9"))).unwrap();
    u.poll();
    assert!(u.left_out_on_line(), "the line does not offer what was left out");
    u.not_now_left_out();
    assert_eq!(u.world_files, "not_now:0.1600.9");
    assert!(u.take_unsaved(), "Not now is not kept with the settings");
    assert!(!u.left_out_on_line(), "the line still asked after Not now");
    assert!(u.left_out.is_some(), "Settings no longer has the offer after Not now");
    u.tx.send(UpdateMsg::LeftOut(lo("0.1601.0"))).unwrap();
    u.poll();
    assert!(u.left_out_on_line(), "a newer release's set did not ask again");
    u.download_left_out();
    assert_eq!(u.world_files, "yes", "Download did not keep a yes");
    assert!(u.left_out_step != LeftOutStep::Idle, "Download did nothing");
}

/// THE FILES LEFT OUT GO TO THE RELEASE THAT LEFT THEM OUT (the critic's eighth look, finding 1: during an
/// update's download, Download on the files it left out took the RUNNING version, whose staging then
/// discarded the update's own files, and the update ran on the older files): the target is the release
/// that left them out, or the version that runs next when that is newer, never an older one.
///
/// Seen red 2026-11-30 with 87266c05c's choice (the waiting version, else the running one): "while v0.1600.9
/// downloads, its files left out went to v0.1600.8".
#[test]
fn the_files_left_out_go_to_the_release_that_left_them_out() {
    let mut u = Updater::new("0.1600.8");
    u.target = UpdateTarget::Desktop;
    let lo = |v: &str| LeftOut { version: v.into(), files: 3, bytes: 300 };
    u.state = UpdateState::Downloading { version: "v0.1600.9".into(), progress: 0.4 };
    assert_eq!(u.left_out_target(&lo("0.1600.9")), "0.1600.9", "while v0.1600.9 downloads, its files left out went to v0.1600.8");
    assert_eq!(u.left_out_target(&lo("0.1600.7")), "0.1600.9", "an older release's files left out went to an older version than the one downloading");
    u.state = UpdateState::Ready { version: "v0.1600.9".into() };
    assert_eq!(u.left_out_target(&lo("0.1600.9")), "0.1600.9");
    u.state = UpdateState::Idle;
    assert_eq!(u.left_out_target(&lo("0.1601.0")), "0.1601.0", "a newer release's files left out (staged, its program not in yet) went to the running version");
    assert_eq!(u.left_out_target(&lo("0.1600.7")), "0.1600.8", "files left out went to a version older than the running one");
}

/// A SYNC FOR AN OLDER RELEASE NEVER TOUCHES A NEWER ONE'S FILES (finding 1, end to end): with v0.1601.0's
/// files staged and waiting, a sync of v0.1600.9 stages nothing, leaves v0.1601.0's folder whole, and keeps
/// the note of files left out (removed only once they are staged).
///
/// Seen red 2026-11-30 with 87266c05c's make_room: "a sync of an older release staged beside a newer one's
/// files: Staged { files: 1, kept: 0 }".
#[test]
fn a_sync_for_an_older_release_never_touches_a_newer_ones_files() {
    let s = setup("desktop_sync_newer_waits", &[("data/a.json", b"old words")], &[("data/a.json", b"old words")], &[("data/a.json", b"new words")], vec![(leak("/v0.1600.9/data/a.json".into()), b"new words".to_vec())], true);
    let newer = data_sync::staging_dir(&s.job.updates, "0.1601.0");
    std::fs::create_dir_all(newer.join(data_sync::FILES_DIR).join("data")).unwrap();
    std::fs::write(newer.join(data_sync::FILES_DIR).join("data/a.json"), b"newer words").unwrap();
    let ready = data_sync::Ready { version: "0.1601.0".into(), program: "0.1601.0".into(), files: vec![listed("data/a.json", b"newer words")], keep_edits: Vec::new(), planned_against: None };
    std::fs::write(newer.join(data_sync::READY_NAME), serde_json::to_vec(&ready).unwrap()).unwrap();
    let note = br#"{"version":"0.1601.0","files":2,"bytes":900}"#;
    std::fs::write(s.job.updates.join(LEFT_OUT_NAME), note).unwrap();
    let mut job = s.job.clone();
    job.fetch_never_had = true;
    let got = sync(&job, &s.signed, &mut |_| true);
    assert!(matches!(got, Synced::Skipped { .. }), "a sync of an older release staged beside a newer one's files: {got:?}");
    assert_eq!(data_sync::ready_of(&newer), Some(ready), "a sync of an older release discarded a newer one's waiting files");
    assert_eq!(std::fs::read(s.job.updates.join(LEFT_OUT_NAME)).ok().as_deref(), Some(&note[..]), "the note of files left out went though nothing was staged");
}

/// A VERSION THAT DOES NOT RUN ON THIS COMPUTER NEVER GOES IN (2026-12-23): the finished file is started once
/// first (trial.rs), only after its bytes proved to be the signed ones; when it does not run, the version in
/// place stays, nothing is kept beside it as if it had been replaced, the refusal is final, and the checked
/// download is kept so Try again costs none. One that runs goes in, and the way back from it is written down.
#[test]
fn a_version_that_does_not_run_here_never_goes_in() {
    let p = program(1);
    let (r, _rx) = reply();
    let mut d = download("dl_trial_no", &p, Some(&p));
    d.job.trial = Some(|file, _, version| if std::fs::read(file).unwrap() == program(1) && version == "v0.1600.9" { Err("a library is missing".into()) } else { Ok(()) });
    let got = download_and_apply(&d.job, &r);
    assert!(matches!(&got, Err(f) if f.key == "app_update.does_not_run" && f.detail == "a library is missing"), "it went in, or was refused for something else: {got:?}");
    assert_eq!(std::fs::read(&d.job.place.exe).unwrap(), b"v0.1600.8", "the version in place changed");
    assert!(!old_exe(&d.job.place.exe).exists(), "the version in place counts as replaced");
    d.job.trial = Some(|_, _, _| Ok(()));
    download_and_apply(&d.job, &r).expect("the program runs now");
    assert_eq!(std::fs::read(&d.job.place.exe).unwrap(), p);
    assert_eq!(d.server.ranges_for(&format!("/v0.1600.9/{ASSET}")).len(), 1, "Try again downloaded it again");
    assert!(way_back::can_go_back(&d.job.place, "0.1600.9"), "the way back from it was not written down");

    let mut d = download("dl_trial_other_bytes", &p, Some(&program(2)));
    d.job.trial = Some(|_, _, _| panic!("bytes that are not the signed ones were started"));
    let got = download_and_apply(&d.job, &r);
    assert!(matches!(&got, Err(f) if f.key == "app_update.not_signed_release"), "{got:?}");
}

/// Only a version newer than the one running is tried: an older one, picked by hand in Settings, may not
/// know the flag, and would open as itself.
#[test]
fn an_older_version_is_not_tried_before_it_goes_in() {
    let mut u = Updater::new("0.1600.8");
    u.available_releases = vec![desktop_release("v0.1600.9"), desktop_release("v0.1600.7")];
    assert!(u.desktop_download("v0.1600.9", false).unwrap().trial.is_some(), "a newer version goes in untried");
    assert!(u.desktop_download("v0.1600.7", false).unwrap().trial.is_none(), "an older version is started to be tried");
}

/// THE VERSION THE PERSON WENT BACK FROM IS NOT INSTALLED BY ITSELF AGAIN (way_back.rs): found by a check it is
/// offered in Settings, for them to choose, and neither downloads nor stands on the line; the version after
/// it installs by itself as always.
#[test]
fn a_version_the_person_went_back_from_is_not_installed_by_itself_again() {
    let found = |version: &str| {
        let mut u = offered_desktop("v0.1601.0", InstallMode::ByItself);
        u.went_back = Some(Record { version: "0.1601.0".into(), ..Default::default() });
        u.available_releases = vec![desktop_release(version)];
        u.evaluate_update();
        u.settle_desktop();
        u
    };
    let u = found("v0.1601.0");
    assert!(matches!(&u.state, UpdateState::Available { version, .. } if version == "v0.1601.0"), "{:?}", u.state);
    assert!(!u.offer_shown(), "the line offers it");
    let u = found("v0.1601.1");
    assert!(matches!(&u.state, UpdateState::Downloading { version, .. } if version == "v0.1601.1"), "the version after it waits too: {:?}", u.state);
}

/// A big part that packing leaves over the smallest size a download may have, as the real one is.
fn big_part(seed: u64) -> Vec<u8> {
    let mut x = seed;
    (0..1_200_000).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x as u8 }).collect()
}

/// `d`, with the program in two parts: v0.1600.8's big part in a folder of its own, the exe the small program.
fn now_in_two(d: &mut Download) {
    let parts = d.job.place.exe.with_file_name("program");
    let place = Place::in_two(&d.job.place.exe, &parts);
    std::fs::write(&place.exe, humanity_first::pack::joined("0.1600.8", b"v0.1600.8")).unwrap();
    let pack = humanity_first::pack::of(&place.exe).unwrap().unwrap();
    let part = humanity_first::pack::take_out(&place.exe, &pack, &parts).unwrap();
    place.write(&Record { version: "0.1600.8".into(), part: Some(part), ..Default::default() }).unwrap();
    d.job.place = place;
}

/// What a start of `place` would run: the version, and its big part's bytes.
fn runs(place: &Place) -> (String, Vec<u8>) {
    let record = place.read().unwrap();
    let (version, part) = record.runs();
    (version.to_string(), std::fs::read(place.check(part.unwrap(), true).unwrap()).unwrap())
}

/// IN TWO PARTS ONLY THE BIG PART GOES IN (2026-12-23): the exe is never touched, the new part is tried by its name
/// before the record names it, the download goes once it is in, the version before stays beside it, and a hold takes
/// it back. One that does not run here leaves the record as it was.
#[test]
fn in_two_parts_an_update_brings_in_the_big_part_alone() {
    let big = big_part(5);
    let file = humanity_first::pack::joined("0.1600.9", &big);
    let mut d = download("dl_in_two", &file, Some(&file));
    now_in_two(&mut d);
    let small = std::fs::read(&d.job.place.exe).unwrap();

    d.job.trial = Some(|_, _, _| Err("a library is missing".into()));
    let got = download_and_apply(&d.job, &reply().0);
    assert!(matches!(&got, Err(f) if f.key == "app_update.does_not_run"), "{got:?}");
    assert_eq!(runs(&d.job.place), ("0.1600.8".to_string(), b"v0.1600.8".to_vec()), "it went in, and does not run");

    d.job.trial = Some(|exe, part, version| {
        let part = part.expect("the new big part is not named");
        assert!(exe.ends_with("HumanityOS.exe") && version == "v0.1600.9" && part.starts_with("HumanityOS-0.1600.9-"), "{} {part}", exe.display());
        assert!(exe.with_file_name("program").join(part).is_file(), "the part named is not there");
        Ok(())
    });
    download_and_apply(&d.job, &reply().0).expect("the program runs now");
    assert!(runs(&d.job.place) == ("0.1600.9".to_string(), big), "the new version is not what a start runs");
    assert!(std::fs::read(&d.job.place.exe).unwrap() == small, "the exe was touched");
    assert!(!old_exe(&d.job.place.exe).exists(), "the exe counts as replaced");
    assert!(!part_of(&d).exists() && part_of(&d).parent() == d.job.place.parts(), "the download stayed, or was beside the exe");
    assert_eq!(d.server.ranges_for(&format!("/v0.1600.9/{ASSET}")).len(), 1, "Try again downloaded it again");
    assert!(way_back::can_go_back(&d.job.place, "0.1600.9"), "the way back from it was not written down");

    way_back::hold(&d.job.place, false).unwrap();
    assert_eq!(runs(&d.job.place).0, "0.1600.8", "a held version is still what a start runs");
}

/// A download that says it is another version inside than the one signed for never goes in.
#[test]
fn in_two_parts_a_big_part_of_another_version_never_goes_in() {
    let file = humanity_first::pack::joined("0.1600.7", &big_part(6));
    let mut d = download("dl_in_two_other", &file, Some(&file));
    now_in_two(&mut d);
    let got = download_and_apply(&d.job, &reply().0);
    assert!(matches!(&got, Err(f) if f.key == "app_update.swap_failed" && f.detail.contains("0.1600.7")), "{got:?}");
    assert_eq!(runs(&d.job.place).0, "0.1600.8");
}

/// A VERSION FROM BEFORE THERE WERE TWO PARTS, picked by hand: it is one whole file and becomes the exe, the big parts
/// go, and the exe before it is kept beside it to go back to.
#[test]
fn in_two_parts_a_version_that_is_one_file_becomes_the_exe() {
    let p = program(7);
    let mut d = download("dl_two_to_one", &p, Some(&p));
    now_in_two(&mut d);
    let small = std::fs::read(&d.job.place.exe).unwrap();
    download_and_apply(&d.job, &reply().0).expect("a version that is one file");
    assert!(std::fs::read(&d.job.place.exe).unwrap() == p, "it is not the exe");
    assert!(std::fs::read(old_exe(&d.job.place.exe)).unwrap() == small, "the exe before it was not kept");
    assert!(d.job.place.found().is_none() && !part_of(&d).exists(), "a big part or the download stayed");
    assert!(way_back::can_go_back(&Place::whole(&d.job.place.exe), "0.1600.9"), "the way back from it was not written down");
}
