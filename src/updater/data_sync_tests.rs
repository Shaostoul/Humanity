//! Smaller updates (src/updater/data_sync.rs, 2026-11-28): only the files that changed, each checked
//! against a hash the signed release vouches for, moved in whole at the next start.

use super::*;
use crate::updater::test_server::{sample, serve, sha256_hex, Mode};

fn listed(path: &str, bytes: &[u8]) -> DataFile {
    DataFile { path: path.into(), size: bytes.len() as u64, sha256: sha256_hex(bytes), world: false, compiled_in: false }
}

fn write(root: &Path, rel: &str, bytes: &[u8]) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, bytes).unwrap();
}

/// Nothing held, the time now: a start with no hold kept.
fn nothing_held(_: &str) -> bool {
    false
}

fn at_start() -> AtStart<'static> {
    AtStart { held: &nothing_held, now: now_secs(), desktop: false }
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// ONLY THE FILES THAT CHANGED ARE FETCHED: a file the app's folder holds as listed (same size, same
/// SHA-256) is not; one with other bytes, another size, or absent is. The files compiled into the
/// program are left to its data folder refresh, and on a phone the files only the 3D world reads are
/// skipped.
///
/// Seen red 2026-11-28 with `holds` answering by size alone: "a file of the same size and other bytes
/// was not fetched: [\"data/c.txt\"]".
#[test]
fn only_the_files_that_changed_are_fetched() {
    let dir = humanity_core::test_temp::dir("data_sync_plan");
    let root = dir.path();
    let (a, b_new, b_old, c) = (sample(1000), b"words of v2".to_vec(), b"words of v1".to_vec(), sample(3000));
    write(root, "data/a.bin", &a);
    write(root, "data/b.txt", &b_old); // the same size as b_new, other bytes
    write(root, "data/items.csv", b"a player's edit");
    let mut compiled = listed("data/items.csv", b"the program's copy");
    compiled.compiled_in = true;
    let mut world = listed("assets/models/tree.glb", &sample(500));
    world.world = true;
    let manifest = DataManifest { version: "0.1580.0".into(), files: vec![listed("data/a.bin", &a), listed("data/b.txt", &b_new), listed("data/c.txt", &c), compiled, world] };
    let names = |w: &Wanted| w.files.iter().map(|f| f.path.clone()).collect::<Vec<_>>();
    let phone = plan(&manifest, root, true);
    assert_eq!(names(&phone), vec!["data/b.txt".to_string(), "data/c.txt".to_string()], "a file of the same size and other bytes was not fetched, or an unchanged one was: {:?}", names(&phone));
    assert_eq!(phone.bytes, (b_new.len() + c.len()) as u64);
    let desktop = plan(&manifest, root, false);
    assert_eq!(names(&desktop), vec!["data/b.txt".to_string(), "data/c.txt".to_string(), "assets/models/tree.glb".to_string()], "the desktop takes the 3D world's files too");
}

/// A DATA MANIFEST IS USED ONLY WHEN THE SIGNED RELEASE VOUCHES FOR IT: its SHA-256 must be the one the
/// signed release manifest names (never a hash from an unsigned place alone), it must be of the release
/// being installed, and every path it lists must stay inside the app's folder.
///
/// Seen red 2026-11-28 with the hash comparison skipped: "a data manifest the signed release does not
/// vouch for was used".
#[test]
fn a_data_manifest_is_used_only_when_the_signed_release_vouches_for_it() {
    let good = br#"{"version":"v0.1580.0","files":[{"path":"data/a.txt","size":1,"sha256":"0000000000000000000000000000000000000000000000000000000000000000"}]}"#;
    let sha = sha256_hex(good);
    assert!(parse_manifest(good, &sha, "0.1580.0").is_ok());
    assert!(parse_manifest(good, &sha256_hex(b"another"), "0.1580.0").is_err(), "a data manifest the signed release does not vouch for was used");
    assert!(parse_manifest(good, &sha, "0.1581.0").is_err(), "another release's data manifest was used");
    for bad in ["../outside", "/abs/path", "data\\x", "C:x", "data//x", "data/./x", ""] {
        assert!(!safe_path(bad), "{bad:?} passed as a path inside the app's folder");
        let text = format!(r#"{{"version":"0.1580.0","files":[{{"path":{bad:?},"size":1,"sha256":"{}"}}]}}"#, "0".repeat(64));
        assert!(parse_manifest(text.as_bytes(), &sha256_hex(text.as_bytes()), "0.1580.0").is_err(), "a manifest listing {bad:?} was used");
    }
    assert!(safe_path("data/library/search-index.json"));
}

/// STAGING CHECKS EVERY FILE AND MARKS THE FOLDER READY ONLY WHEN ALL ARRIVED: each file is fetched
/// from the release's tag into the staging folder and checked against its hash; a file whose bytes are
/// not the listed ones (served wrong by a mirror, say) is refused and deleted, and no ready mark is
/// written; with every file right the mark lists them, and staging again fetches nothing.
///
/// Seen red 2026-11-28 with the ready mark written before the files were checked: "a staging folder
/// with a refused file was marked ready".
#[test]
fn staging_checks_every_file_and_marks_ready_only_when_all_arrived() {
    let (a, b) = (sample(200_000), b"the words of the release".to_vec());
    let tag = "v0.1580.0";
    let good = serve(vec![(leak(format!("/{tag}/data/a.bin")), a.clone()), (leak(format!("/{tag}/data/b.txt")), b.clone())], Mode::Ranges);
    let files = vec![listed("data/a.bin", &a), listed("data/b.txt", &b)];
    let dir = humanity_core::test_temp::dir("data_sync_stage");
    let staging = staging_dir(dir.path(), tag);

    let wrong = serve(vec![(leak(format!("/{tag}/data/a.bin")), a.clone()), (leak(format!("/{tag}/data/b.txt")), b"not the listed words".to_vec())], Mode::Ranges);
    let got = stage(tag, tag, &files, &staging, &[&wrong.base], &mut |_| true);
    assert!(matches!(&got, Err(StageError::Mismatch { path, .. }) if path == "data/b.txt"), "a file with other bytes was taken: {got:?}");
    assert!(ready_of(&staging).is_none(), "a staging folder with a refused file was marked ready");
    assert!(!staging.join(FILES_DIR).join("data/b.txt").exists() && !staging.join(FILES_DIR).join("data/b.txt.part").exists(), "the refused file was kept");

    stage(tag, tag, &files, &staging, &[&good.base], &mut |_| true).expect("every file right");
    let ready = ready_of(&staging).expect("marked ready once every file arrived");
    assert_eq!(ready, Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files: files.clone(), keep_edits: Vec::new(), from: String::new() });
    assert!(good.ranges_for(&format!("/{tag}/data/a.bin")).is_empty(), "a.bin, already staged and checked by the first attempt, was fetched again");
    let before = good.seen.lock().unwrap().len();
    stage(tag, tag, &files, &staging, &[&good.base], &mut |_| true).expect("staging again");
    assert_eq!(good.seen.lock().unwrap().len(), before, "staging again fetched files already staged and checked");
}

/// A STOP HALFWAY LEAVES THE APP'S FOLDER AS IT WAS, AND THE NEXT ATTEMPT CONTINUES: staging writes
/// nothing into the app's folder, and the files that arrived stay staged for the next attempt, which
/// fetches only the rest.
#[test]
fn a_stop_halfway_leaves_the_app_folder_as_it_was_and_continues() {
    let (a, b) = (sample(100_000), sample(100_001));
    let tag = "v0.1581.0";
    let server = serve(vec![(leak(format!("/{tag}/data/a.bin")), a.clone()), (leak(format!("/{tag}/data/b.bin")), b.clone())], Mode::Ranges);
    let files = vec![listed("data/a.bin", &a), listed("data/b.bin", &b)];
    let dir = humanity_core::test_temp::dir("data_sync_stop");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    write(&root, "data/a.bin", b"the old a");
    let staging = staging_dir(&updates, tag);
    // Stop once the first file is in.
    let got = stage(tag, tag, &files, &staging, &[&server.base], &mut |done| done < a.len() as u64 + 10);
    assert_eq!(got, Err(StageError::Stopped));
    assert_eq!(std::fs::read(root.join("data/a.bin")).unwrap(), b"the old a", "staging wrote into the app's folder");
    assert!(ready_of(&staging).is_none());
    stage(tag, tag, &files, &staging, &[&server.base], &mut |_| true).expect("the next attempt finishes");
    assert_eq!(server.ranges_for(&format!("/{tag}/data/a.bin")).len(), 1, "the file that arrived before the stop was fetched again");
}

/// THE MOVE AT START IS WHOLE, AND FINISHES AFTER A CRASH: the ready files of the running program take
/// their places by rename; a start that died after moving some moves the rest at the next start; the
/// staging folder then goes and "Updated to" is noted once. A ready folder for a newer program (its
/// install not done yet) is kept; one for an older program goes.
///
/// Seen red 2026-11-28 with a file already in place counted as missing: "a start after a crash did
/// not finish the move: Unfinished(...)".
#[test]
fn the_move_at_start_is_whole_and_finishes_after_a_crash() {
    let dir = humanity_core::test_temp::dir("data_sync_commit");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    let (a, b, c) = (sample(10), sample(20), sample(30));
    let files = vec![listed("data/a.bin", &a), listed("data/b.bin", &b), listed("assets/icons/c.png", &c)];
    let staging = staging_dir(&updates, "0.1580.0");
    for (f, bytes) in files.iter().zip([&a, &b, &c]) {
        write(&staging.join(FILES_DIR), &f.path, bytes);
    }
    write(&root, "data/a.bin", b"old a");
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files: files.clone(), keep_edits: Vec::new(), from: String::new() }).unwrap()).unwrap();
    // A newer program's ready folder (waiting for its install), and an older program's.
    let ready_folder = |version: &str| {
        let folder = staging_dir(&updates, version);
        std::fs::create_dir_all(&folder).unwrap();
        write_whole(&folder.join(READY_NAME), &serde_json::to_vec(&Ready { version: version.into(), program: version.into(), files: vec![], keep_edits: Vec::new(), from: String::new() }).unwrap()).unwrap();
        folder
    };
    let (newer, older) = (ready_folder("0.1590.0"), ready_folder("0.1570.0"));
    // The crash: the first file was moved, then the app ended.
    std::fs::rename(staging.join(FILES_DIR).join("data/a.bin"), root.join("data/a.bin")).unwrap();

    let got = commit(&updates, &root, "0.1580.0", &at_start());
    assert_eq!(got, Commit::Moved { version: "0.1580.0".into(), files: 3 }, "a start after a crash did not finish the move: {got:?}");
    for (f, bytes) in files.iter().zip([&a, &b, &c]) {
        assert_eq!(&std::fs::read(root.join(&f.path)).unwrap(), bytes, "{} is not the release's", f.path);
    }
    assert!(!staging.exists(), "the staging folder stayed after the move");
    assert!(newer.exists(), "the newer program's ready files were removed before its install");
    assert!(!older.exists(), "an older program's staging folder was kept");
    assert_eq!(take_updated(&updates), Some("0.1580.0".into()));
    assert_eq!(take_updated(&updates), None, "\"Updated to\" said twice");
    assert_eq!(commit(&updates, &root, "0.1580.0", &at_start()), Commit::Nothing, "a second start moved something again");
}

/// A FILE CHANGED AFTER IT WAS CHECKED IS NOT MOVED IN: the move checks each staged file's hash again;
/// one that no longer matches stops the move (the folder dropped, the app's own copy left as it was),
/// and the next update fetches it again.
#[test]
fn a_file_changed_after_it_was_checked_is_not_moved_in() {
    let dir = humanity_core::test_temp::dir("data_sync_tampered");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    let a = sample(64);
    let files = vec![listed("data/a.bin", &a)];
    let staging = staging_dir(&updates, "0.1580.0");
    write(&staging.join(FILES_DIR), "data/a.bin", b"changed after the check");
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files, keep_edits: Vec::new(), from: String::new() }).unwrap()).unwrap();
    write(&root, "data/a.bin", b"the app's own copy");
    assert!(matches!(commit(&updates, &root, "0.1580.0", &at_start()), Commit::Unfinished(_)));
    assert_eq!(std::fs::read(root.join("data/a.bin")).unwrap(), b"the app's own copy", "a file that no longer matched was moved in");
    assert!(!staging.exists(), "the folder with a changed file was kept");
}

/// THE MOVE IS ALL OR NOTHING (2026-11-29, the critic: a rename that failed part-way left the start
/// on a mix of old and new files): the second file cannot take its place (a folder stands there), so
/// the first file, already moved, goes back to the staging folder, the app's own copy back to its
/// place, the ready mark stays for the next start, and a note says so for the line.
///
/// Seen red 2026-11-29 against the move that stopped where it failed: "the first file stayed moved
/// in while the second failed: \"a of v2\"".
#[test]
fn the_move_is_all_or_nothing() {
    let dir = humanity_core::test_temp::dir("data_sync_all_or_nothing");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    let (a, b) = (b"a of v2".to_vec(), b"b of v2".to_vec());
    let files = vec![listed("data/a.txt", &a), listed("data/b.txt", &b)];
    let staging = staging_dir(&updates, "0.1580.0");
    write(&staging.join(FILES_DIR), "data/a.txt", &a);
    write(&staging.join(FILES_DIR), "data/b.txt", &b);
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files, keep_edits: Vec::new(), from: String::new() }).unwrap()).unwrap();
    write(&root, "data/a.txt", b"a of v1");
    // b's place is a folder with something in it: the rename cannot take it.
    write(&root, "data/b.txt/inside", b"x");
    let got = commit(&updates, &root, "0.1580.0", &at_start());
    assert!(matches!(got, Commit::Unfinished(_)), "{got:?}");
    let a_now = std::fs::read(root.join("data/a.txt")).unwrap();
    assert_eq!(a_now, b"a of v1", "the first file stayed moved in while the second failed: {:?}", String::from_utf8_lossy(&a_now));
    assert_eq!(std::fs::read(staging.join(FILES_DIR).join("data/a.txt")).unwrap(), a, "the moved file did not go back to the staging folder");
    assert!(ready_of(&staging).is_some(), "the ready mark went, so the next start cannot try again");
    assert!(!root.join("data/a.txt.hos-before-update").exists(), "the kept copy was left beside its place");
    assert!(take_unfinished(&updates).is_some(), "nothing says the move was put back");
    // The obstacle gone, the next start moves both in and clears the kept copies.
    std::fs::remove_dir_all(root.join("data/b.txt")).unwrap();
    assert_eq!(commit(&updates, &root, "0.1580.0", &at_start()), Commit::Moved { version: "0.1580.0".into(), files: 2 });
    assert_eq!(std::fs::read(root.join("data/a.txt")).unwrap(), a);
    assert!(!root.join("data/a.txt.hos-before-update").exists());
}

/// AN OLDER RELEASE'S FILES STILL WAITING ARE DROPPED WHEN A NEWER ONE IS STAGED (2026-11-29, the
/// critic): the newer release was planned against the app's folder as it is, so the older files,
/// moved in later, would put back what the newer one changed back.
///
/// Seen red 2026-11-29 with download_with not dropping them: "v0.1580.0's files, superseded, still
/// wait".
#[test]
fn an_older_releases_files_are_dropped_when_a_newer_one_is_staged() {
    let dir = humanity_core::test_temp::dir("data_sync_drop_older");
    let updates = dir.path().join("updates");
    let older = staging_dir(&updates, "0.1580.0");
    std::fs::create_dir_all(&older).unwrap();
    write_whole(&older.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1579.0".into(), files: vec![], keep_edits: Vec::new(), from: String::new() }).unwrap()).unwrap();
    let plan = Plan { files: vec![], file_bytes: 0, apk: None, program: "0.1579.0".into() };
    download_with(&plan, "v0.1581.0", &updates, &[], &mut |_| true).expect("an empty plan stages");
    assert!(!older.exists(), "v0.1580.0's files, superseded, still wait");
    assert!(ready_of(&staging_dir(&updates, "0.1581.0")).is_some());
}

/// A RELEASE THAT CHANGES ONLY FILES COUNTS AS INSTALLED for the program it was moved in for: the move
/// notes its version beside the program's, so the updater does not offer it again; another program
/// (installed since) makes the note moot.
#[test]
fn a_release_that_changes_only_files_counts_as_installed() {
    let dir = humanity_core::test_temp::dir("data_sync_data_only");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    let a = sample(64);
    let staging = staging_dir(&updates, "0.1581.0");
    write(&staging.join(FILES_DIR), "data/a.bin", &a);
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1581.0".into(), program: "0.1580.0".into(), files: vec![listed("data/a.bin", &a)], keep_edits: Vec::new(), from: String::new() }).unwrap()).unwrap();
    mark_gated(&updates, "0.1581.0", now_secs());
    assert_eq!(commit(&updates, &root, "0.1580.0", &at_start()), Commit::Moved { version: "0.1581.0".into(), files: 1 });
    assert_eq!(data_version(&updates, "0.1580.0"), Some("0.1581.0".into()));
    assert_eq!(data_version(&updates, "0.1582.0"), None, "a program installed since makes the note moot");
}

fn held_1582(v: &str) -> bool {
    v.trim_start_matches('v') == "0.1582.0"
}

/// A RELEASE OF FILES ONLY IS MOVED IN ONLY AFTER A FRESH READ OF ITS HOLD, AND NEVER WHEN A KEPT HOLD
/// HOLDS IT (2026-11-29, the critic's second look: staged at 23:00, held at 23:30, a morning start
/// moved it in before any check): with no mark of a read it waits; with a mark older than two hours it
/// waits; held, its folder is dropped and nothing moves; with a fresh mark and no hold it moves in.
///
/// Seen red 2026-11-29 against the commit that asked neither: "a release of files only with no read of
/// its hold was moved in: Moved { ... }".
#[test]
fn a_release_of_files_only_moves_in_only_after_a_fresh_hold_read() {
    let dir = humanity_core::test_temp::dir("data_sync_files_only_gate");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    let a = sample(64);
    let stage_it = |version: &str| {
        let staging = staging_dir(&updates, version);
        write(&staging.join(FILES_DIR), "data/a.bin", &a);
        write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: version.into(), program: "0.1580.0".into(), files: vec![listed("data/a.bin", &a)], keep_edits: Vec::new(), from: String::new() }).unwrap()).unwrap();
        staging
    };
    let staging = stage_it("0.1582.0");
    let now = now_secs();
    let got = commit(&updates, &root, "0.1580.0", &AtStart { held: &nothing_held, now, desktop: false });
    assert_eq!(got, Commit::Nothing, "a release of files only with no read of its hold was moved in: {got:?}");
    assert!(staging.exists() && !root.join("data/a.bin").exists());
    mark_gated(&updates, "0.1582.0", now - GATE_FRESH_SECS - 60);
    assert_eq!(commit(&updates, &root, "0.1580.0", &AtStart { held: &nothing_held, now, desktop: false }), Commit::Nothing, "a stale read let it in");
    mark_gated(&updates, "0.1582.0", now);
    assert_eq!(commit(&updates, &root, "0.1580.0", &AtStart { held: &held_1582, now, desktop: false }), Commit::Nothing, "a held release of files only was moved in");
    assert!(!staging.exists(), "a held release's files were kept");
    assert!(!root.join("data/a.bin").exists());
    stage_it("0.1582.0");
    mark_gated(&updates, "0.1582.0", now);
    assert_eq!(commit(&updates, &root, "0.1580.0", &AtStart { held: &nothing_held, now, desktop: false }), Commit::Moved { version: "0.1582.0".into(), files: 1 });
}

/// A START FINISHES OR FULLY UNDOES A HALF-DONE MOVE BEFORE ANYTHING ELSE (2026-11-29, the critic's
/// second look): an earlier start moved a.txt in (its old copy kept beside it) and died; now b.txt's
/// staged copy fails its hash, so the folder cannot be moved in: a.txt goes back to the staging folder,
/// its old copy back to its place, no kept copy is left, and only then is the folder dropped.
///
/// Seen red 2026-11-29 against the move that dropped the folder at once: "a.txt stayed the new one
/// with the folder gone: \"a of v2\"".
#[test]
fn a_start_undoes_a_half_done_move_before_dropping_a_broken_folder() {
    let dir = humanity_core::test_temp::dir("data_sync_half_move");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    let (a, b) = (b"a of v2".to_vec(), b"b of v2".to_vec());
    let files = vec![listed("data/a.txt", &a), listed("data/b.txt", &b)];
    let staging = staging_dir(&updates, "0.1580.0");
    write(&staging.join(FILES_DIR), "data/b.txt", b"b changed after its check");
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files, keep_edits: Vec::new(), from: String::new() }).unwrap()).unwrap();
    // The earlier start's half: a.txt moved in, its old copy kept beside it.
    write(&root, "data/a.txt", &a);
    write(&root, "data/a.txt.hos-before-update", b"a of v1");
    std::fs::create_dir_all(staging.join(FILES_DIR).join("data")).unwrap();
    assert!(matches!(commit(&updates, &root, "0.1580.0", &at_start()), Commit::Unfinished(_)));
    let a_now = std::fs::read(root.join("data/a.txt")).unwrap();
    assert_eq!(a_now, b"a of v1", "a.txt stayed the new one with the folder gone: {:?}", String::from_utf8_lossy(&a_now));
    assert!(!root.join("data/a.txt.hos-before-update").exists(), "the kept copy was left");
    assert!(!staging.exists(), "the broken folder was kept after the undo finished");
}

/// A file's address on the release's tag.
#[test]
fn a_files_address_is_the_tag_and_its_path() {
    assert_eq!(file_url(SOURCE, "v0.1580.0", "data/i18n/en.json"), "https://raw.githubusercontent.com/Shaostoul/Humanity/v0.1580.0/data/i18n/en.json");
    assert_eq!(file_url("http://x/", "v1", "a b/é.txt"), "http://x/v1/a%20b/%C3%A9.txt");
}

fn held_1583(v: &str) -> bool {
    v.trim_start_matches('v') == "0.1583.0"
}

/// A HELD PROGRAM'S FILES ARE NEVER MOVED IN AT A DESKTOP'S START (2026-11-29, the critic's third look:
/// a release swapped in before its hold was read had its files moved in at the next start): with a kept
/// hold on the program's own release, a desktop's start drops its files; a phone's start (Android already
/// put the program in place) moves them in.
///
/// Seen red 2026-11-29 with only releases of files only dropped: "a held program's files were moved in
/// at a desktop's start: Moved { ... }".
#[test]
fn a_held_programs_files_are_never_moved_in_at_a_desktops_start() {
    let a = sample(64);
    let stage_it = |tag: &str| {
        let dir = humanity_core::test_temp::dir(tag);
        let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
        let staging = staging_dir(&updates, "0.1583.0");
        write(&staging.join(FILES_DIR), "data/a.bin", &a);
        write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1583.0".into(), program: "0.1583.0".into(), files: vec![listed("data/a.bin", &a)], keep_edits: Vec::new(), from: String::new() }).unwrap()).unwrap();
        (dir, root, updates, staging)
    };
    let (_dir, root, updates, staging) = stage_it("data_sync_held_desktop");
    let got = commit(&updates, &root, "0.1583.0", &AtStart { held: &held_1583, now: now_secs(), desktop: true });
    assert_eq!(got, Commit::Nothing, "a held program's files were moved in at a desktop's start: {got:?}");
    assert!(!staging.exists() && !root.join("data/a.bin").exists(), "a held program's files were kept or moved");
    let (_dir, root, updates, _) = stage_it("data_sync_held_phone");
    assert_eq!(commit(&updates, &root, "0.1583.0", &AtStart { held: &held_1583, now: now_secs(), desktop: false }), Commit::Moved { version: "0.1583.0".into(), files: 1 });
}

/// Make `link` a junction (Windows; a symlink elsewhere) to the folder `target`, as every rig links its
/// data/ to the checkout's.
fn link_dir(link: &Path, target: &Path) {
    #[cfg(windows)]
    {
        let out = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(link).arg(target).output().expect("run mklink");
        assert!(out.status.success(), "mklink /J failed: {}", String::from_utf8_lossy(&out.stderr));
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).expect("make the link");
}

/// THE MOVE NEVER FOLLOWS A LINK (2026-11-29, the critic's third look: a rig's data folder whose
/// subfolders are junctions into a checkout would have had a release's files moved into the checkout):
/// a file whose place is reached through a junction stops the whole move before anything moves, the
/// folder the link points at untouched, and the staged files are dropped.
///
/// Seen red 2026-11-29 without the check: "a release's file was moved through a link into
/// .../outside/a.bin"; and with the refusal only logged: "a move refused at a link was not said on the
/// line" (the fifth look).
#[test]
fn the_move_never_follows_a_link() {
    let dir = humanity_core::test_temp::dir("data_sync_link");
    let (root, updates, outside) = (dir.path().join("root"), dir.path().join("updates"), dir.path().join("outside"));
    let (a, b) = (sample(32), sample(48));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    link_dir(&root.join("linked"), &outside);
    let staging = staging_dir(&updates, "0.1584.0");
    write(&staging.join(FILES_DIR), "data/b.bin", &b);
    write(&staging.join(FILES_DIR), "linked/a.bin", &a);
    let files = vec![listed("data/b.bin", &b), listed("linked/a.bin", &a)];
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1584.0".into(), program: "0.1584.0".into(), files, keep_edits: Vec::new(), from: String::new() }).unwrap()).unwrap();
    let got = commit(&updates, &root, "0.1584.0", &at_start());
    assert!(!outside.join("a.bin").exists(), "a release's file was moved through a link into {}", outside.join("a.bin").display());
    assert!(matches!(&got, Commit::Unfinished(why) if why.contains("link")), "the move did not stop at the link: {got:?}");
    assert!(!root.join("data/b.bin").exists(), "a file moved in before the move stopped");
    assert!(!staging.exists(), "the staged files of a release reached through a link were kept");
    assert!(take_unfinished(&updates).is_some_and(|why| why.contains("link")), "a move refused at a link was not said on the line");
}

/// A HELD VERSION'S FILES GO BACK AFTER A ROLL BACK, AND A DESKTOP'S MOVE RECORDS WHAT ITS FOLDER HOLDS
/// (2026-11-29, the critic's fourth look: a roll back swapped only the exe, so the version before ran
/// on the held version's files, and a later update planned against the running release called them
/// "your edits"): a desktop's move of v0.1585.0 replaces a.bin and adds b.bin, keeps the copy it replaced
/// and notes the new hashes; marked to go back (desktop.rs `roll_back`), the next start puts a.bin's copy
/// back, removes b.bin and the record is as it was. A phone's move keeps nothing and records nothing.
///
/// Seen red 2026-11-29 with the replaced copies dropped as on a phone: "a.bin did not go back".
#[test]
fn a_held_versions_files_go_back_after_a_roll_back() {
    let dir = humanity_core::test_temp::dir("data_sync_put_back");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    let (old_a, new_a, new_b) = (sample(40), sample(41), sample(42));
    write(&root, "data/a.bin", &old_a);
    let before = Held { files: [("data/a.bin".to_string(), sha256_hex(&old_a))].into_iter().collect(), ..Default::default() };
    write_held(&updates, &before).unwrap();
    let stage_it = |updates: &Path| {
        let staging = staging_dir(updates, "0.1585.0");
        write(&staging.join(FILES_DIR), "data/a.bin", &new_a);
        write(&staging.join(FILES_DIR), "data/b.bin", &new_b);
        let files = vec![listed("data/a.bin", &new_a), listed("data/b.bin", &new_b)];
        write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1585.0".into(), program: "0.1585.0".into(), files, keep_edits: Vec::new(), from: String::new() }).unwrap()).unwrap();
    };
    stage_it(&updates);
    let desktop = AtStart { held: &nothing_held, now: now_secs(), desktop: true };
    assert_eq!(commit(&updates, &root, "0.1585.0", &desktop), Commit::Moved { version: "0.1585.0".into(), files: 2 });
    assert_eq!(std::fs::read(root.join("data/b.bin")).unwrap(), new_b);
    let after = held_of(&updates).expect("a record after the move");
    assert_eq!(after.files.get("data/a.bin"), Some(&sha256_hex(&new_a)), "the record does not name the moved file");
    assert_eq!(after.files.get("data/b.bin"), Some(&sha256_hex(&new_b)));
    mark_put_back(&updates, "0.1585.0");
    put_back_marked(&updates, &root, "0.1584.9");
    assert_eq!(std::fs::read(root.join("data/a.bin")).unwrap(), old_a, "a.bin did not go back");
    assert!(!root.join("data/b.bin").exists(), "the file the held version added stayed");
    assert_eq!(held_of(&updates), Some(before), "the record is not as it was");
    assert!(!updates.join(PUT_BACK_NAME).exists(), "the mark stayed");

    let phone_dir = humanity_core::test_temp::dir("data_sync_put_back_phone");
    let (root, updates) = (phone_dir.path().join("root"), phone_dir.path().join("updates"));
    write(&root, "data/a.bin", &old_a);
    stage_it(&updates);
    assert_eq!(commit(&updates, &root, "0.1585.0", &at_start()), Commit::Moved { version: "0.1585.0".into(), files: 2 });
    assert!(held_of(&updates).is_none(), "a phone's move wrote a desktop's record");
    assert!(std::fs::read_dir(&updates).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().starts_with(REPLACED_PREFIX)), "a phone's move kept what it replaced");
}

/// Stage release `version` for its own program (staged by `from`): a.bin replaced and b.bin added.
fn stage_ab(updates: &Path, version: &str, from: &str, a: &[u8], b: &[u8]) {
    let staging = staging_dir(updates, version);
    write(&staging.join(FILES_DIR), "data/a.bin", a);
    write(&staging.join(FILES_DIR), "data/b.bin", b);
    let files = vec![listed("data/a.bin", a), listed("data/b.bin", b)];
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: version.into(), program: version.into(), files, keep_edits: Vec::new(), from: from.into() }).unwrap()).unwrap();
}

fn desktop_start() -> AtStart<'static> {
    AtStart { held: &nothing_held, now: now_secs(), desktop: true }
}

/// A RE-RUN OF A DESKTOP'S MOVE KEEPS THE COPIES IT REPLACED (2026-11-29, the critic's fifth look: a re-run
/// dropped the copies the first run kept and called every file "added", so a later roll back deleted
/// a.bin, which the version before had shipped): the move of v0.1586.0 is done, its staging folder's
/// removal "fails" (its ready mark is back), the next start runs the move again, and a roll back still
/// puts a.bin's old copy back and removes only b.bin.
///
/// Seen red 2026-11-29 with the re-run dropping its own copies: "a.bin was deleted by the roll back".
#[test]
fn a_rerun_of_a_move_keeps_the_copies_it_replaced() {
    let dir = humanity_core::test_temp::dir("data_sync_rerun");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    let (old_a, new_a, new_b) = (sample(50), sample(51), sample(52));
    write(&root, "data/a.bin", &old_a);
    stage_ab(&updates, "0.1586.0", "", &new_a, &new_b);
    assert_eq!(commit(&updates, &root, "0.1586.0", &desktop_start()), Commit::Moved { version: "0.1586.0".into(), files: 2 });
    // The removal of the staging folder failed: its ready mark is back, its files are gone.
    let staging = staging_dir(&updates, "0.1586.0");
    std::fs::create_dir_all(staging.join(FILES_DIR)).unwrap();
    let files = vec![listed("data/a.bin", &new_a), listed("data/b.bin", &new_b)];
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1586.0".into(), program: "0.1586.0".into(), files, keep_edits: Vec::new(), from: String::new() }).unwrap()).unwrap();
    assert_eq!(commit(&updates, &root, "0.1586.0", &desktop_start()), Commit::Moved { version: "0.1586.0".into(), files: 2 });
    put_back(&updates, &root, "0.1586.0").expect("the put back");
    assert_eq!(std::fs::read(root.join("data/a.bin")).ok(), Some(old_a), "a.bin was deleted by the roll back");
    assert!(!root.join("data/b.bin").exists());
}

/// THE MOVE LOCK LETS ONE COPY OF THE APP MOVE FILES AT A TIME (2026-11-29, the critic's fifth look: two
/// copies started at once could run the same move together): while one holds the lock, another waits
/// for it, and gets it only once it is let go.
///
/// Seen red 2026-11-29 with the lock taking nothing: "the second copy moved files while the first held
/// the lock".
#[test]
fn the_move_lock_lets_one_copy_of_the_app_move_at_a_time() {
    let dir = humanity_core::test_temp::dir("data_sync_lock");
    let updates = dir.path().join("updates");
    let first = MoveLock::take(&updates).expect("the first lock");
    let released = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (u2, r2) = (updates.clone(), released.clone());
    let second = std::thread::spawn(move || {
        let _lock = MoveLock::take(&u2).expect("the second lock");
        r2.load(std::sync::atomic::Ordering::SeqCst)
    });
    std::thread::sleep(std::time::Duration::from_millis(300));
    released.store(true, std::sync::atomic::Ordering::SeqCst);
    drop(first);
    assert!(second.join().unwrap(), "the second copy moved files while the first held the lock");
}

/// A PUT BACK KEEPS EDITS MADE AFTER THE MOVE (2026-11-29, the critic's fifth look: a roll back overwrote
/// or removed each file without asking whether it was still what the move wrote): the person edits a.bin
/// and b.bin after v0.1587.0 moved them in; the roll back puts a.bin's old copy back and removes b.bin,
/// but first keeps both edits in kept-edits/v0.1587.0-put-back/, and the line is told once.
///
/// Seen red 2026-11-29 with no comparison: "the edit made after the move was destroyed".
#[test]
fn a_put_back_keeps_edits_made_after_the_move() {
    let dir = humanity_core::test_temp::dir("data_sync_put_back_edits");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    let (old_a, new_a, new_b) = (sample(60), sample(61), sample(62));
    write(&root, "data/a.bin", &old_a);
    stage_ab(&updates, "0.1587.0", "0.1586.9", &new_a, &new_b);
    assert_eq!(commit(&updates, &root, "0.1587.0", &desktop_start()), Commit::Moved { version: "0.1587.0".into(), files: 2 });
    write(&root, "data/a.bin", b"the person's a, after the move");
    write(&root, "data/b.bin", b"the person's b, after the move");
    mark_put_back(&updates, "0.1587.0");
    put_back_marked(&updates, &root, "0.1586.9");
    assert_eq!(std::fs::read(root.join("data/a.bin")).unwrap(), old_a);
    assert!(!root.join("data/b.bin").exists());
    let kept = root.join(KEPT_EDITS_DIR).join("v0.1587.0-put-back");
    assert_eq!(std::fs::read(kept.join("data/a.bin")).ok().as_deref(), Some(&b"the person's a, after the move"[..]), "the edit made after the move was destroyed");
    assert_eq!(std::fs::read(kept.join("data/b.bin")).ok().as_deref(), Some(&b"the person's b, after the move"[..]));
    assert!(take_kept(&updates).is_some_and(|(n, _)| n == 2), "the line was not told");
}

/// A PUT BACK GOES ON ONLY WHILE THE VERSION BEFORE THE MOVE RUNS (2026-11-29, the critic's fifth look: a
/// mark that stopped part-way was applied at a later version's start, after that version planned
/// against a half-restored folder): under the held version itself the mark waits; under a later version
/// it is dropped and nothing goes back; under the version before the move it goes back.
///
/// Seen red 2026-11-29 with the version not asked: "a later version's start put the held version's files
/// back".
#[test]
fn a_put_back_goes_on_only_while_the_version_before_runs() {
    let dir = humanity_core::test_temp::dir("data_sync_put_back_when");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    let (old_a, new_a, new_b) = (sample(70), sample(71), sample(72));
    write(&root, "data/a.bin", &old_a);
    stage_ab(&updates, "0.1588.0", "0.1587.9", &new_a, &new_b);
    assert_eq!(commit(&updates, &root, "0.1588.0", &desktop_start()), Commit::Moved { version: "0.1588.0".into(), files: 2 });
    mark_put_back(&updates, "0.1588.0");
    put_back_marked(&updates, &root, "0.1588.0");
    assert!(put_back_pending(&updates) && std::fs::read(root.join("data/a.bin")).unwrap() == new_a, "the held version's own start put its files back, or dropped the mark");
    put_back_marked(&updates, &root, "0.1589.0");
    assert_eq!(std::fs::read(root.join("data/a.bin")).unwrap(), new_a, "a later version's start put the held version's files back");
    assert!(!put_back_pending(&updates), "the mark stayed under a later version");
    mark_put_back(&updates, "0.1588.0");
    put_back_marked(&updates, &root, "0.1587.9");
    assert_eq!(std::fs::read(root.join("data/a.bin")).unwrap(), old_a, "the version before did not get its files back");
}
