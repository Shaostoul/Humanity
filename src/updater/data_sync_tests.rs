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
    assert_eq!(ready, Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files: files.clone(), keep_edits: Vec::new() });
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files: files.clone(), keep_edits: Vec::new() }).unwrap()).unwrap();
    // A newer program's ready folder (waiting for its install), and an older program's.
    let ready_folder = |version: &str| {
        let folder = staging_dir(&updates, version);
        std::fs::create_dir_all(&folder).unwrap();
        write_whole(&folder.join(READY_NAME), &serde_json::to_vec(&Ready { version: version.into(), program: version.into(), files: vec![], keep_edits: Vec::new() }).unwrap()).unwrap();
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files, keep_edits: Vec::new() }).unwrap()).unwrap();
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files, keep_edits: Vec::new() }).unwrap()).unwrap();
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
    write_whole(&older.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1579.0".into(), files: vec![], keep_edits: Vec::new() }).unwrap()).unwrap();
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1581.0".into(), program: "0.1580.0".into(), files: vec![listed("data/a.bin", &a)], keep_edits: Vec::new() }).unwrap()).unwrap();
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
        write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: version.into(), program: "0.1580.0".into(), files: vec![listed("data/a.bin", &a)], keep_edits: Vec::new() }).unwrap()).unwrap();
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files, keep_edits: Vec::new() }).unwrap()).unwrap();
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
        write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1583.0".into(), program: "0.1583.0".into(), files: vec![listed("data/a.bin", &a)], keep_edits: Vec::new() }).unwrap()).unwrap();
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1584.0".into(), program: "0.1584.0".into(), files, keep_edits: Vec::new() }).unwrap()).unwrap();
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
        write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1585.0".into(), program: "0.1585.0".into(), files, keep_edits: Vec::new() }).unwrap()).unwrap();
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

/// Stage release `version` for its own program: a.bin replaced and b.bin added.
fn stage_ab(updates: &Path, version: &str, a: &[u8], b: &[u8]) {
    let staging = staging_dir(updates, version);
    write(&staging.join(FILES_DIR), "data/a.bin", a);
    write(&staging.join(FILES_DIR), "data/b.bin", b);
    let files = vec![listed("data/a.bin", a), listed("data/b.bin", b)];
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: version.into(), program: version.into(), files, keep_edits: Vec::new() }).unwrap()).unwrap();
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
    stage_ab(&updates, "0.1586.0", &new_a, &new_b);
    assert_eq!(commit(&updates, &root, "0.1586.0", &desktop_start()), Commit::Moved { version: "0.1586.0".into(), files: 2 });
    // The removal of the staging folder failed: its ready and moved marks are back (a removal that fails
    // leaves the folder with both), its files are gone.
    let staging = staging_dir(&updates, "0.1586.0");
    std::fs::create_dir_all(staging.join(FILES_DIR)).unwrap();
    let files = vec![listed("data/a.bin", &new_a), listed("data/b.bin", &new_b)];
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1586.0".into(), program: "0.1586.0".into(), files, keep_edits: Vec::new() }).unwrap()).unwrap();
    write_whole(&staging.join(MOVED_NAME), b"{}").unwrap();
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
    stage_ab(&updates, "0.1587.0", &new_a, &new_b);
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

/// A PUT BACK WAITS ONLY WHILE THE HELD VERSION ITSELF RUNS, AND IS FINISHED UNDER ANY OTHER (the critic's
/// fifth and sixth looks): under the held version the mark waits; under a later version it is finished,
/// never dropped (dropping it left files already put back counted as the person's edits, stale for good;
/// no update plans while it is pending, so finishing it there converges).
///
/// Seen red 2026-11-29 with the mark dropped under a later version: "a later version's start left the
/// held version's files in place".
#[test]
fn a_put_back_waits_only_while_the_held_version_runs() {
    let dir = humanity_core::test_temp::dir("data_sync_put_back_when");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    let (old_a, new_a, new_b) = (sample(70), sample(71), sample(72));
    write(&root, "data/a.bin", &old_a);
    stage_ab(&updates, "0.1588.0", &new_a, &new_b);
    assert_eq!(commit(&updates, &root, "0.1588.0", &desktop_start()), Commit::Moved { version: "0.1588.0".into(), files: 2 });
    mark_put_back(&updates, "0.1588.0");
    put_back_marked(&updates, &root, "0.1588.0");
    assert!(put_back_pending(&updates) && std::fs::read(root.join("data/a.bin")).unwrap() == new_a, "the held version's own start put its files back, or dropped the mark");
    put_back_marked(&updates, &root, "0.1589.0");
    assert_eq!(std::fs::read(root.join("data/a.bin")).unwrap(), old_a, "a later version's start left the held version's files in place");
    assert!(!root.join("data/b.bin").exists() && !put_back_pending(&updates));
}

// ── THE FAULT SWEEP (2026-11-29, the critic's sixth look) ────────────────────────────────────────────
// A move, its undo and a put back are stopped after EVERY disk operation in turn (data_sync.rs `fault`:
// a crash, from that operation on; or one operation failing alone, as a file held open does; or one
// failing alone and a crash some operations later, inside the undo it caused), then run again, and the
// folder must come out the same each time: no file lost, the record matching the folder, every edit of
// the person's in place or kept, and the files the version the program expects. Rounds four to six of
// the critic's looks each found one interruption point that broke this; this test tries them all.

const SW_FROM: &str = "0.1590.0";
const SW_TO: &str = "0.1591.0";
const OLD_A: &[u8] = b"a of v0.1590.0";
const OLD_C: &[u8] = b"c of v0.1590.0";
const EDIT_C: &[u8] = b"the person's c, from before the update";
const OLD_D: &[u8] = b"d of v0.1590.0";
const NEW_A: &[u8] = b"a of v0.1591.0";
const NEW_B: &[u8] = b"b of v0.1591.0";
const NEW_C: &[u8] = b"c of v0.1591.0";
const LATER_A: &[u8] = b"the person's a, after the move";
const LATER_B: &[u8] = b"the person's b, after the move";

/// A folder holding v0.1590.0's files (a.bin untouched; c.bin the person's edit of a file the release
/// changes; d.bin untouched, not in the release), its record saying so, and v0.1591.0 staged for its own
/// program: a.bin and c.bin replaced (c.bin's edit to be kept), b.bin added.
fn sweep_folder() -> (humanity_core::test_temp::TempPath, PathBuf, PathBuf) {
    let dir = humanity_core::test_temp::dir("data_sync_sweep");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    write(&root, "data/a.bin", OLD_A);
    write(&root, "data/c.bin", EDIT_C);
    write(&root, "data/d.bin", OLD_D);
    write_held(&updates, &sweep_record()).unwrap();
    let staging = staging_dir(&updates, SW_TO);
    for (p, b) in [("data/a.bin", NEW_A), ("data/b.bin", NEW_B), ("data/c.bin", NEW_C)] {
        write(&staging.join(FILES_DIR), p, b);
    }
    let files = vec![listed("data/a.bin", NEW_A), listed("data/b.bin", NEW_B), listed("data/c.bin", NEW_C)];
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: SW_TO.into(), program: SW_TO.into(), files, keep_edits: vec!["data/c.bin".into()] }).unwrap()).unwrap();
    (dir, root, updates)
}

/// The record of the folder before the move.
fn sweep_record() -> Held {
    let base_files = [("data/a.bin", OLD_A), ("data/c.bin", OLD_C), ("data/d.bin", OLD_D)].into_iter().map(|(p, b)| (p.to_string(), sha256_hex(b))).collect();
    Held { base_files, ..Default::default() }
}

fn read(root: &Path, rel: &str) -> Option<Vec<u8>> {
    std::fs::read(root.join(rel)).ok()
}

/// Every file under `dir` whose name ends in `end`.
fn files_ending(dir: &Path, end: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.to_string_lossy().ends_with(end) {
                found.push(p);
            }
        }
    }
    found
}

/// The folder after the move: v0.1591.0's files (a.bin `a`: the release's, or the person's edit made
/// after it moved in), d.bin untouched, the person's c kept, the copies the move replaced kept for a roll
/// back, the record naming what the move wrote, no copy left beside a place, the staging folder gone.
fn moved_ok(root: &Path, updates: &Path, a: &[u8]) -> Result<(), String> {
    let want = |rel: &str, bytes: &[u8]| if read(root, rel).as_deref() == Some(bytes) { Ok(()) } else { Err(format!("{rel} is {:?}", read(root, rel).map(|b| String::from_utf8_lossy(&b).to_string()))) };
    want("data/a.bin", a)?;
    want("data/b.bin", NEW_B)?;
    want("data/c.bin", NEW_C)?;
    want("data/d.bin", OLD_D)?;
    want(&format!("{KEPT_EDITS_DIR}/v{SW_TO}/data/c.bin"), EDIT_C).map_err(|e| format!("the person's c was not kept: {e}"))?;
    let held = held_of(updates).ok_or("no record")?;
    for (rel, bytes) in [("data/a.bin", NEW_A), ("data/b.bin", NEW_B), ("data/c.bin", NEW_C)] {
        if held.files.get(rel) != Some(&sha256_hex(bytes)) {
            return Err(format!("the record does not name what the move wrote at {rel}: {held:?}"));
        }
    }
    if held.base_files != sweep_record().base_files {
        return Err(format!("the record lost what the install came with: {held:?}"));
    }
    let r = replaced_of(updates, SW_TO).ok_or("what the move replaced was not noted")?;
    if !(r.replaced.contains(&"data/a.bin".to_string()) && r.replaced.contains(&"data/c.bin".to_string()) && r.added == vec!["data/b.bin".to_string()]) {
        return Err(format!("what the move replaced is noted wrong: {r:?}"));
    }
    let copies = updates.join(format!("{REPLACED_PREFIX}{SW_TO}")).join(FILES_DIR);
    if read(&copies, "data/a.bin").as_deref() != Some(OLD_A) || read(&copies, "data/c.bin").as_deref() != Some(EDIT_C) {
        return Err("the copies the move replaced were not kept for a roll back".into());
    }
    let beside = files_ending(root, BEFORE_SUFFIX);
    if !beside.is_empty() {
        return Err(format!("copies left beside their places: {beside:?}"));
    }
    if staging_dir(updates, SW_TO).exists() {
        return Err("the staging folder stayed".into());
    }
    Ok(())
}

/// The folder after the put back: v0.1590.0's files again (c.bin the person's own), b.bin gone, the
/// person's edit of b made after the move kept, the record as it was, the copies and the mark gone.
fn put_back_ok(root: &Path, updates: &Path) -> Result<(), String> {
    let want = |rel: &str, bytes: &[u8]| if read(root, rel).as_deref() == Some(bytes) { Ok(()) } else { Err(format!("{rel} is {:?}", read(root, rel).map(|b| String::from_utf8_lossy(&b).to_string()))) };
    want("data/a.bin", OLD_A)?;
    want("data/c.bin", EDIT_C)?;
    want("data/d.bin", OLD_D)?;
    if root.join("data/b.bin").exists() {
        return Err("b.bin, which the held version added, stayed".into());
    }
    want(&format!("{KEPT_EDITS_DIR}/v{SW_TO}-put-back/data/b.bin"), LATER_B).map_err(|e| format!("the person's b was not kept: {e}"))?;
    let kept_a = format!("{KEPT_EDITS_DIR}/v{SW_TO}-put-back/data/a.bin");
    if root.join(&kept_a).exists() {
        return Err("a.bin, put back already, was taken for the person's edit".into());
    }
    if held_of(updates) != Some(sweep_record()) {
        return Err(format!("the record is not as it was: {:?}", held_of(updates)));
    }
    // (The copies folder may stay when its removal failed: harmless, and the next move removes it.)
    if put_back_pending(updates) {
        return Err("the mark stayed".into());
    }
    Ok(())
}

fn sweep_commit(root: &Path, updates: &Path) -> Commit {
    commit(updates, root, SW_TO, &desktop_start())
}

/// The disk operations a run of `work` takes from a fresh sweep folder, uninterrupted.
fn ops_of(work: impl Fn(&Path, &Path)) -> usize {
    let (_dir, root, updates) = sweep_folder();
    fault(Some(Fault { alone: None, crash: None }));
    work(&root, &updates);
    let n = disk_ops();
    fault(None);
    n
}

/// EVERY INTERRUPTION OF A MOVE, ITS UNDO OR A PUT BACK CONVERGES AT THE NEXT START (2026-11-29, the
/// critic's sixth look; the sweep above). For each disk operation of a move in turn: a crash there; a
/// crash there and the person then editing a file already moved in (a finished move whose folder stayed
/// must never be undone); that one operation failing alone (the move is undone, then tried again); and it
/// failing alone with a crash at each of the undo's operations after it. Then for each operation of a put
/// back: a crash there, and it failing alone. Each is run again, and the folder must be the same.
///
/// Seen red 2026-11-29 against the move and the put back before this look: the put back that went on
/// after a crash "a crash in the put back ... crash: Some(3) }: data/a.bin is None" (the file it had put
/// back taken for an edit, its place left empty); the finished move run again after an edit "a crash in
/// the move, then an edit ... crash: Some(3) }: data/b.bin is None" (undone, its files gone with the
/// staging folder).
#[test]
fn every_interruption_converges() {
    let move_ops = ops_of(|root, updates| {
        sweep_commit(root, updates);
    });
    assert!(move_ops > 8, "the move took only {move_ops} disk operations: the sweep would test little");
    let run = |what: &str, f: Fault, edit_after: bool| {
        let (_dir, root, updates) = sweep_folder();
        fault(Some(f));
        sweep_commit(&root, &updates);
        fault(None);
        let a = if edit_after && read(&root, "data/a.bin").as_deref() == Some(NEW_A) {
            std::fs::write(root.join("data/a.bin"), LATER_A).unwrap();
            LATER_A
        } else {
            NEW_A
        };
        sweep_commit(&root, &updates);
        sweep_commit(&root, &updates);
        if let Err(e) = moved_ok(&root, &updates, a) {
            panic!("{what} {f:?}: {e}");
        }
    };
    for n in 1..=move_ops + 1 {
        run("a crash in the move", Fault { alone: None, crash: Some(n) }, false);
        run("a crash in the move, then an edit", Fault { alone: None, crash: Some(n) }, true);
        run("one operation of the move failing", Fault { alone: Some(n), crash: None }, false);
        for m in n + 1..=n + 16 {
            run("one operation failing, then a crash in its undo", Fault { alone: Some(n), crash: Some(m) }, false);
        }
    }

    // The put back, from a finished move whose b.bin the person then edited.
    let ready_for_put_back = || {
        let (dir, root, updates) = sweep_folder();
        sweep_commit(&root, &updates);
        moved_ok(&root, &updates, NEW_A).expect("the move before the put back");
        std::fs::write(root.join("data/b.bin"), LATER_B).unwrap();
        mark_put_back(&updates, SW_TO);
        (dir, root, updates)
    };
    let put_back_ops = {
        let (_dir, root, updates) = ready_for_put_back();
        fault(Some(Fault { alone: None, crash: None }));
        put_back_marked(&updates, &root, SW_FROM);
        let n = disk_ops();
        fault(None);
        put_back_ok(&root, &updates).expect("an uninterrupted put back");
        n
    };
    for p in 1..=put_back_ops + 1 {
        for (what, f) in [("a crash in the put back", Fault { alone: None, crash: Some(p) }), ("one operation of the put back failing", Fault { alone: Some(p), crash: None })] {
            let (_dir, root, updates) = ready_for_put_back();
            fault(Some(f));
            put_back_marked(&updates, &root, SW_FROM);
            fault(None);
            // The next start may be a later version's (no update planned meanwhile).
            put_back_marked(&updates, &root, "0.1592.0");
            put_back_marked(&updates, &root, SW_FROM);
            if let Err(e) = put_back_ok(&root, &updates) {
                panic!("{what} {f:?}: {e}");
            }
        }
    }
}

/// A FINISHED MOVE WHOSE STAGING FOLDER STAYED IS NEVER UNDONE (the critic's sixth look: the folder's
/// removal failed in silence, the person edited one moved file, and the next start undid the move, the
/// other files going with the folder): the person's edit stays, every other file stays the release's.
///
/// Seen red 2026-11-29 against the move before this look: "b.bin went with the undone move".
#[test]
fn a_finished_move_whose_folder_stayed_is_never_undone() {
    let (_dir, root, updates) = sweep_folder();
    // Every operation but the staging folder's removal: the last one.
    let all = ops_of(|root, updates| {
        sweep_commit(root, updates);
    });
    fault(Some(Fault { alone: Some(all), crash: None }));
    sweep_commit(&root, &updates);
    fault(None);
    assert!(staging_dir(&updates, SW_TO).exists(), "the sweep's last operation is not the staging folder's removal");
    std::fs::write(root.join("data/a.bin"), LATER_A).unwrap();
    sweep_commit(&root, &updates);
    assert_eq!(read(&root, "data/b.bin").as_deref(), Some(NEW_B), "b.bin went with the undone move");
    moved_ok(&root, &updates, LATER_A).unwrap();
}

/// A NEWER RELEASE'S STAGING NEVER REMOVES AN OLDER FOLDER WHOSE MOVE HAS BEGUN (the critic's sixth look:
/// only a start finishes or undoes a move; removed while staging a newer release, a move cut off half done
/// would have left copies beside their places and a record that no longer matched the folder): a folder
/// whose move reached its last file, and one with a staged copy gone, stay; one only waiting goes.
///
/// Seen red 2026-11-29 with every older folder removed: "a folder whose move had begun was removed".
#[test]
fn staging_a_newer_release_never_removes_a_move_begun() {
    let dir = humanity_core::test_temp::dir("data_sync_older_begun");
    let updates = dir.path().join("updates");
    let (a, b) = (sample(80), sample(81));
    let stage = |version: &str| {
        let staging = staging_dir(&updates, version);
        write(&staging.join(FILES_DIR), "data/a.bin", &a);
        write(&staging.join(FILES_DIR), "data/b.bin", &b);
        let files = vec![listed("data/a.bin", &a), listed("data/b.bin", &b)];
        write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: version.into(), program: version.into(), files, keep_edits: Vec::new() }).unwrap()).unwrap();
        staging
    };
    let finished = stage("0.1593.0");
    write_whole(&finished.join(MOVED_NAME), b"{}").unwrap();
    let half = stage("0.1593.1");
    std::fs::remove_file(half.join(FILES_DIR).join("data/a.bin")).unwrap();
    let waiting = stage("0.1593.2");
    drop_older_staging(&updates, "v0.1594.0");
    assert!(finished.exists() && half.exists(), "a folder whose move had begun was removed");
    assert!(!waiting.exists(), "a folder only waiting stayed");
}
