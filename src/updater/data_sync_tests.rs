//! Smaller updates (src/updater/data_sync.rs, 2026-11-28): only the files that changed, each checked
//! against a hash the signed release vouches for, moved in whole at the next start.

use super::*;
use crate::updater::test_server::{sample, serve, sha256_hex, Mode};

fn listed(path: &str, bytes: &[u8]) -> DataFile {
    DataFile { path: path.into(), size: bytes.len() as u64, sha256: sha256_hex(bytes), world: false, compiled_in: false, optional: false }
}

fn write(root: &Path, rel: &str, bytes: &[u8]) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, bytes).unwrap();
}

/// Nothing held, the time now: a start with no hold kept.
/// The signed route inspects no update APK (the update APK's own route: update_apk_tests.rs).
fn no_inspect(_: &Path, _: &str) -> Result<Vec<u8>, super::super::phone::Refusal> {
    Err(super::super::phone::Refusal::UpdateApkRefused("this test inspects no update APK".into()))
}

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

/// AN OPTIONAL FILE IS THE PERSON'S TO ASK FOR, AND KEPT UP TO DATE ONCE HELD (2026-12-09, the map packs,
/// docs/design/platforms.md S8): the phone app's APK leaves the map packs out and the Maps page fetches
/// them when a person asks, so a phone's update never fetches one the folder does not hold (that would
/// put the 82.6 MB back into every phone's first update); a desktop's skips one the person removed on
/// Settings > Data (`REMOVED_MARK`; one it never had is fetched: desktop_tests.rs, BUG-482); one the
/// folder holds with other bytes is fetched like any other changed file.
///
/// Seen red 2026-12-09 with `not_asked_for` answering false: "an optional file the folder does not
/// hold was fetched: [\"data/maps/packs/f00-000002.hmpack\"]".
#[test]
fn an_optional_file_is_fetched_only_when_the_folder_holds_it() {
    let dir = humanity_core::test_temp::dir("data_sync_optional");
    let root = dir.path();
    let (held_old, held_new, absent) = (sample(700), sample(701), sample(900));
    write(root, "data/maps/packs/f00-000001.hmpack", &held_old);
    let mut kept = listed("data/maps/packs/f00-000001.hmpack", &held_new);
    kept.optional = true;
    let mut away = listed("data/maps/packs/f00-000002.hmpack", &absent);
    away.optional = true;
    let manifest = DataManifest { version: "0.1590.0".into(), files: vec![kept, away] };
    let names = |w: &Wanted| w.files.iter().map(|f| f.path.clone()).collect::<Vec<_>>();
    let want = vec!["data/maps/packs/f00-000001.hmpack".to_string()];
    let phone = plan(&manifest, root, true);
    assert_eq!(names(&phone), want, "an optional file the folder does not hold was fetched: {:?}", names(&phone));
    std::fs::write(root.join("data/maps/packs").join(REMOVED_MARK), b"").unwrap();
    let desktop = crate::updater::desktop::plan(&manifest, &Held::default(), root);
    assert_eq!(names(&desktop.wanted), want, "the desktop fetched an optional file the person removed: {:?}", names(&desktop.wanted));
    assert!(desktop.never_had.files.is_empty(), "the desktop offered an optional file as one the install never had");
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
    assert_eq!(ready, Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files: files.clone(), keep_edits: Vec::new(), planned_against: None });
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files: files.clone(), keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
    // A newer program's ready folder (waiting for its install), and an older program's.
    let ready_folder = |version: &str| {
        let folder = staging_dir(&updates, version);
        std::fs::create_dir_all(&folder).unwrap();
        write_whole(&folder.join(READY_NAME), &serde_json::to_vec(&Ready { version: version.into(), program: version.into(), files: vec![], keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
        folder
    };
    let (newer, older) = (ready_folder("0.1590.0"), ready_folder("0.1570.0"));
    // The crash: the move began (its moving mark, written before any file leaves its place), the first
    // file was moved, then the app ended. (Without the mark this is a folder missing a staged file, which
    // no move leaves and which is dropped: a_ready_folder_missing_a_staged_file_is_never_moved_in.)
    write(&staging, MOVING_NAME, b"0.1580.0");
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files, keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files, keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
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
    write_whole(&older.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1579.0".into(), files: vec![], keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
    let plan = Plan { files: vec![], file_bytes: 0, apk: None, program: "0.1579.0".into() };
    download_with(&plan, "v0.1581.0", &updates, &[], no_inspect, &mut |_| true).expect("an empty plan stages");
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1581.0".into(), program: "0.1580.0".into(), files: vec![listed("data/a.bin", &a)], keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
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
        write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: version.into(), program: "0.1580.0".into(), files: vec![listed("data/a.bin", &a)], keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1580.0".into(), program: "0.1580.0".into(), files, keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
    // The earlier start's half: its moving mark, a.txt moved in, its old copy kept beside it.
    write(&staging, MOVING_NAME, b"0.1580.0");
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
        write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1583.0".into(), program: "0.1583.0".into(), files: vec![listed("data/a.bin", &a)], keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1584.0".into(), program: "0.1584.0".into(), files, keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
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
        write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1585.0".into(), program: "0.1585.0".into(), files, keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: version.into(), program: version.into(), files, keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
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
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1586.0".into(), program: "0.1586.0".into(), files, keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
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

// ── THE FAULT SWEEP (2026-11-29, the critic's sixth and seventh looks) ──────────────────────────────
// Every start here is the REAL start (data_sync.rs `start`, the one the app runs: the trash, a held
// version's put back, the record, the commit), stopped after EVERY disk operation in turn (data_sync.rs
// `fault`): a crash, from that operation on; one operation failing alone, as a file held open does; or
// one failing alone and a crash some operations later, inside the undo it caused. A folder removal that
// fails deletes part of the folder first, as Windows does around a file held open (data_sync.rs
// `remove_part_of`). Then the next starts run, and the folder must come out right: no file lost, the
// record matching the folder, every edit of the person's in place or kept, the files the version the
// program expects.
//
// THE LESSON (the critic's seventh look): a fault sweep proves only the states its fixture can reach. The
// sixth look's sweep stopped operations before they ran, used one staging folder, and ran a different
// start sequence from the real one, and every failure the seventh look found sat exactly where those
// assumptions broke. So this one runs the real start, removes folders part-way, edits a file after a
// crash so the undo meets the person's work, rolls back from every state a failed start leaves, runs the
// phone's path through its files-only gate, and tries to make a second staging folder
// (only_one_staging_folder_is_ever_in_play).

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

/// Stage v0.1591.0 for its own program: a.bin and c.bin replaced (c.bin's edit to be kept), b.bin added.
fn stage_sweep(updates: &Path) {
    let staging = staging_dir(updates, SW_TO);
    for (p, b) in [("data/a.bin", NEW_A), ("data/b.bin", NEW_B), ("data/c.bin", NEW_C)] {
        write(&staging.join(FILES_DIR), p, b);
    }
    let files = vec![listed("data/a.bin", NEW_A), listed("data/b.bin", NEW_B), listed("data/c.bin", NEW_C)];
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: SW_TO.into(), program: SW_TO.into(), files, keep_edits: vec!["data/c.bin".into()], planned_against: None }).unwrap()).unwrap();
}

/// A folder holding v0.1590.0's files (a.bin untouched; c.bin the person's edit of a file the release
/// changes; d.bin untouched, not in the release), its record saying so, and v0.1591.0 staged.
fn sweep_folder() -> (humanity_core::test_temp::TempPath, PathBuf, PathBuf) {
    let dir = humanity_core::test_temp::dir("data_sync_sweep");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    write(&root, "data/a.bin", OLD_A);
    write(&root, "data/c.bin", EDIT_C);
    write(&root, "data/d.bin", OLD_D);
    write_held(&updates, &sweep_record()).unwrap();
    stage_sweep(&updates);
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

fn want(root: &Path, rel: &str, bytes: &[u8]) -> Result<(), String> {
    match read(root, rel) {
        Some(b) if b == bytes => Ok(()),
        got => Err(format!("{rel} is {:?}", got.map(|b| String::from_utf8_lossy(&b).to_string()))),
    }
}

/// Nothing a move or a removal leaves behind: no copy beside a place, no trash.
fn no_leftovers(root: &Path, updates: &Path) -> Result<(), String> {
    let beside = files_ending(root, BEFORE_SUFFIX);
    if !beside.is_empty() {
        return Err(format!("copies left beside their places: {beside:?}"));
    }
    let trash: Vec<_> = std::fs::read_dir(updates).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(TRASH_PREFIX)).map(|e| e.path()).collect();
    if !trash.is_empty() {
        return Err(format!("trash left: {trash:?}"));
    }
    Ok(())
}

/// The folder after the move: v0.1591.0's files (a.bin `a`: the release's, or the person's edit made
/// after it moved in), d.bin untouched, the person's c kept, the copies the move replaced kept for a roll
/// back, the record naming what the move wrote, the staging folder gone, nothing left over.
fn moved_ok(root: &Path, updates: &Path, a: &[u8]) -> Result<(), String> {
    want(root, "data/a.bin", a)?;
    want(root, "data/b.bin", NEW_B)?;
    want(root, "data/c.bin", NEW_C)?;
    want(root, "data/d.bin", OLD_D)?;
    want(root, &format!("{KEPT_EDITS_DIR}/v{SW_TO}/data/c.bin"), EDIT_C).map_err(|e| format!("the person's c was not kept: {e}"))?;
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
    let mut replaced = r.replaced.clone();
    replaced.sort();
    if replaced != ["data/a.bin", "data/c.bin"] || r.added != ["data/b.bin"] {
        return Err(format!("what the move replaced is noted wrong: {r:?}"));
    }
    let copies = updates.join(format!("{REPLACED_PREFIX}{SW_TO}")).join(FILES_DIR);
    if read(&copies, "data/a.bin").as_deref() != Some(OLD_A) || read(&copies, "data/c.bin").as_deref() != Some(EDIT_C) {
        return Err("the copies the move replaced were not kept for a roll back".into());
    }
    if staging_dir(updates, SW_TO).exists() {
        return Err("the staging folder stayed".into());
    }
    no_leftovers(root, updates)
}

/// The folder after an undo that met the person's edit of a.bin, made after an earlier start moved it in:
/// the edit in place, the copy a.bin replaced kept beside the data folder, everything else as before the
/// move, the record as it was, the folder dropped (the release's files come with the next update).
fn dropped_ok(root: &Path, updates: &Path) -> Result<(), String> {
    want(root, "data/a.bin", LATER_A)?;
    want(root, &format!("{KEPT_EDITS_DIR}/v{SW_TO}-undone/data/a.bin"), OLD_A).map_err(|e| format!("the copy a.bin replaced was not kept: {e}"))?;
    if root.join("data/b.bin").exists() {
        return Err("b.bin, which the dropped move brought, stayed".into());
    }
    want(root, "data/c.bin", EDIT_C)?;
    want(root, "data/d.bin", OLD_D)?;
    if held_of(updates) != Some(sweep_record()) {
        return Err(format!("the record is not as it was: {:?}", held_of(updates)));
    }
    if staging_dir(updates, SW_TO).exists() || replaced_of(updates, SW_TO).is_some() {
        return Err("the dropped move's folder or record stayed".into());
    }
    no_leftovers(root, updates)
}

/// The folder after the held version was rolled back: v0.1590.0's files again (c.bin the person's own),
/// b.bin gone, the person's edit of b kept when they made one, the record as it was, no record of what
/// the move changed, the mark gone; a staging folder of the held version only when its move never began.
fn rolled_back_ok(root: &Path, updates: &Path, b_edited: bool) -> Result<(), String> {
    want(root, "data/a.bin", OLD_A)?;
    want(root, "data/c.bin", EDIT_C)?;
    want(root, "data/d.bin", OLD_D)?;
    if root.join("data/b.bin").exists() {
        return Err("b.bin, which the held version added, stayed".into());
    }
    if b_edited {
        want(root, &format!("{KEPT_EDITS_DIR}/v{SW_TO}-put-back/data/b.bin"), LATER_B).map_err(|e| format!("the person's b was not kept: {e}"))?;
    }
    if root.join(format!("{KEPT_EDITS_DIR}/v{SW_TO}-put-back/data/a.bin")).exists() {
        return Err("a.bin, put back already, was taken for the person's edit".into());
    }
    if held_of(updates) != Some(sweep_record()) {
        return Err(format!("the record is not as it was: {:?}", held_of(updates)));
    }
    if replaced_of(updates, SW_TO).is_some() {
        return Err("the record of what the move changed stayed".into());
    }
    if put_back_pending(updates) {
        return Err("the mark stayed".into());
    }
    let staging = staging_dir(updates, SW_TO);
    if staging.exists() && begun(&staging) {
        return Err("the held version's begun move stayed".into());
    }
    no_leftovers(root, updates)
}

/// The folder as it was before the move: nothing of v0.1591.0 in place, the record as it was, no record
/// of a move, nothing left over (a waiting folder discarded before it moved).
fn untouched_ok(root: &Path, updates: &Path) -> Result<(), String> {
    want(root, "data/a.bin", OLD_A)?;
    want(root, "data/c.bin", EDIT_C)?;
    want(root, "data/d.bin", OLD_D)?;
    if root.join("data/b.bin").exists() {
        return Err("b.bin came".into());
    }
    if held_of(updates) != Some(sweep_record()) || replaced_of(updates, SW_TO).is_some() {
        return Err(format!("the record changed: {:?}", held_of(updates)));
    }
    no_leftovers(root, updates)
}

fn held_to(v: &str) -> bool {
    v.trim_start_matches('v') == SW_TO
}

/// The real start (data_sync.rs `start`) of a desktop running `running`.
fn sweep_start(root: &Path, updates: &Path, running: &str, held: &dyn Fn(&str) -> bool) -> Commit {
    start(updates, root, running, &AtStart { held, now: now_secs(), desktop: true })
}

/// Run one start of `running` under the fault `f`, then clear it; answers the disk operations it took.
fn faulted(root: &Path, updates: &Path, running: &str, held: &dyn Fn(&str) -> bool, f: Fault) -> usize {
    fault(Some(f));
    sweep_start(root, updates, running, held);
    let n = disk_ops();
    fault(None);
    n
}

/// The disk operations `work` takes, uninterrupted, from the folder `prepare` makes.
fn ops_of(prepare: impl Fn() -> (humanity_core::test_temp::TempPath, PathBuf, PathBuf), work: impl Fn(&Path, &Path)) -> usize {
    let (_dir, root, updates) = prepare();
    fault(Some(Fault { alone: None, crash: None }));
    work(&root, &updates);
    let n = disk_ops();
    fault(None);
    n
}

fn move_ops() -> usize {
    ops_of(sweep_folder, |root, updates| {
        sweep_start(root, updates, SW_TO, &nothing_held);
    })
}

/// What one run of the move did: whether the person's edit fell inside a move not yet finished, and the
/// disk operations its faulted starts took (a fault numbered past them never fired, so the loops below
/// stop there: every later number is the same run again).
struct Run {
    unfinished: bool,
    first_ops: usize,
    then_ops: usize,
}

/// One run: the first start under `first`, the person's edit of a.bin when asked and it moved in, the
/// next start under `then`, two plain starts; then the folder must be moved in (or, after the edit, the
/// move dropped with the copy a.bin replaced kept).
fn move_run(what: &str, first: Fault, edit: bool, then: Option<Fault>) -> Run {
    let (_dir, root, updates) = sweep_folder();
    let first_ops = faulted(&root, &updates, SW_TO, &nothing_held, first);
    let edited = edit && read(&root, "data/a.bin").as_deref() == Some(NEW_A);
    let staging = staging_dir(&updates, SW_TO);
    let unfinished = edited && staging.exists() && !moved(&staging);
    if edited {
        std::fs::write(root.join("data/a.bin"), LATER_A).unwrap();
    }
    let then_ops = then.map_or(0, |t| faulted(&root, &updates, SW_TO, &nothing_held, t));
    sweep_start(&root, &updates, SW_TO, &nothing_held);
    sweep_start(&root, &updates, SW_TO, &nothing_held);
    let ok = if edited { moved_ok(&root, &updates, LATER_A).or_else(|e| dropped_ok(&root, &updates).map_err(|d| format!("{e}; nor dropped: {d}"))) } else { moved_ok(&root, &updates, NEW_A) };
    if let Err(e) = ok {
        panic!("{what} {first:?} then {then:?}: {e}");
    }
    Run { unfinished, first_ops, then_ops }
}

/// EVERY INTERRUPTION OF A MOVE CONVERGES AT THE NEXT STARTS (2026-11-29, the critic's sixth and seventh
/// looks; the sweep above), every start the real one: for each disk operation of a move in turn, a crash
/// there; a crash and the person then editing a.bin once it moved in; that operation failing alone (the
/// move is undone, then done again); and failing alone with a crash at each operation of the undo after
/// it.
///
/// Seen red 2026-11-29 against the sixth look's move: "a crash in the move, then an edit ... crash:
/// Some(3) }: data/b.bin is None".
#[test]
fn every_interruption_converges() {
    let move_ops = move_ops();
    assert!(move_ops > 8, "the move took only {move_ops} disk operations: the sweep would test little");
    for n in 1..=move_ops + 1 {
        let crash = Fault { alone: None, crash: Some(n) };
        move_run("a crash in the move", crash, false, None);
        move_run("a crash in the move, then an edit", crash, true, None);
        move_run("one operation of the move failing", Fault { alone: Some(n), crash: None }, false, None);
        for m in n + 1.. {
            if move_run("one operation failing, then a crash in its undo", Fault { alone: Some(n), crash: Some(m) }, false, None).first_ops < m {
                break;
            }
        }
    }
}

/// AN UNDO THAT MEETS THE PERSON'S EDIT CONVERGES (the critic's seventh look: a crash after a.bin moved in,
/// the person's edit of it, then a lone failure, and a later roll back left a.bin's place empty): for each
/// operation of a move a crash leaves unfinished with a.bin moved in, the person edits a.bin, and each
/// operation of the next start fails alone in turn, with a crash at each operation of the undo it causes
/// too. The undo keeps the person's a.bin in place and the copy it replaced in
/// `kept-edits/v<version>-undone/`, and drops the folder; every later start finishes that, and never does
/// the move again over the edit.
///
/// Seen red 2026-11-30 with the undo deleting the earlier copy: "the copy a.bin replaced was not kept";
/// taking the person's file back into staging: "data/a.bin is Some(\"a of v0.1590.0\")"; not deciding to
/// drop the folder on meeting the edit (the move done again over it): "what the move replaced is noted
/// wrong".
#[test]
fn an_undo_meeting_the_persons_edit_converges() {
    let move_ops = move_ops();
    let mut undone = 0;
    for n in 1..=move_ops + 1 {
        let crash = Fault { alone: None, crash: Some(n) };
        if !move_run("a crash in the move, then an edit", crash, true, None).unfinished {
            continue;
        }
        undone += 1;
        for j in 1.. {
            if move_run("a crash, an edit, then one operation of the next start failing", crash, true, Some(Fault { alone: Some(j), crash: None })).then_ops < j {
                break;
            }
            for m in j + 1.. {
                if move_run("a crash, an edit, then a failure and a crash in its undo", crash, true, Some(Fault { alone: Some(j), crash: Some(m) })).then_ops < m {
                    break;
                }
            }
        }
    }
    assert!(undone > 0, "no crash left a.bin moved in and the move unfinished: the test tests nothing");
}

/// A MOVE BEGUN IS NEVER TAKEN FOR A FOLDER THAT ONLY WAITS (its moving mark, data_sync.rs `MOVING_NAME`,
/// written before the first file leaves its place): one operation of the move fails alone, the app ends
/// at each operation after it in turn (in the move or in the undo the failure causes), and before any
/// start goes on (the next start's first operation failed), staging a newer release makes room. A move
/// stopped between a.bin going aside and the staged a.bin taking its place, or an undo stopped between
/// taking a.bin back into staging and putting its earlier copy in its place, leaves every staged file
/// there and a.bin's place empty, which without the mark looks like a folder that only waits: making
/// room keeps it, and the next starts finish it (a folder that truly only waited is discarded, nothing
/// of it moved in).
///
/// Seen red 2026-11-30 with only an undo's mark (written as the undo began): "a lone failure at 2, the
/// app ending at 3, then room made: data/a.bin is None; nor untouched: data/a.bin is None"; and with the
/// moving mark not written: the same.
#[test]
fn a_move_begun_is_never_taken_for_a_folder_that_only_waits() {
    let move_ops = move_ops();
    for n in 1..=move_ops {
        for m in n + 1.. {
            let (_dir, root, updates) = sweep_folder();
            if faulted(&root, &updates, SW_TO, &nothing_held, Fault { alone: Some(n), crash: Some(m) }) < m {
                break;
            }
            let _ = make_room(&updates, "v0.1592.0");
            sweep_start(&root, &updates, SW_TO, &nothing_held);
            sweep_start(&root, &updates, SW_TO, &nothing_held);
            if let Err(e) = moved_ok(&root, &updates, NEW_A).or_else(|e| untouched_ok(&root, &updates).map_err(|u| format!("{e}; nor untouched: {u}"))) {
                panic!("a lone failure at {n}, the app ending at {m}, then room made: {e}");
            }
        }
    }
}

/// EVERY ROLL BACK CONVERGES (the critic's sixth and seventh looks): for each operation of the first start
/// failing alone (a move undone and done again, a copy still beside its place, the record unwritten, the
/// staging folder left), the person's edit of b.bin when it moved in, then the held version rolled back
/// with a crash or a lone failure at each operation of the start that puts it back, the next start the
/// version before's or a later one's. Everything is as before the move, the person's b kept.
///
/// Seen red 2026-11-29 against the sixth look's put back: "a crash in the put back ... crash: Some(3) }:
/// data/a.bin is None"; and 2026-11-30 with the put back going on over a move of the held version not yet
/// finished: "data/a.bin is Some(\"a of v0.1591.0\")"; with its record of what the move changed left in
/// place: "the record of what the move changed stayed"; with the start not putting back: "the mark
/// stayed".
#[test]
fn every_roll_back_converges() {
    let move_ops = move_ops();
    let ready_for_put_back = |j: usize| {
        let (dir, root, updates) = sweep_folder();
        faulted(&root, &updates, SW_TO, &nothing_held, Fault { alone: Some(j), crash: None });
        let moved_in = read(&root, "data/b.bin").as_deref() == Some(NEW_B);
        if moved_in {
            std::fs::write(root.join("data/b.bin"), LATER_B).unwrap();
        }
        mark_put_back(&updates, SW_TO);
        (dir, root, updates, moved_in)
    };
    for j in 1..=move_ops + 1 {
        let put_back_ops = ops_of(
            || {
                let (dir, root, updates, _) = ready_for_put_back(j);
                (dir, root, updates)
            },
            |root, updates| {
                sweep_start(root, updates, SW_FROM, &held_to);
            },
        );
        for p in 1..=put_back_ops + 1 {
            for (what, f, next) in [
                ("a crash in the put back", Fault { alone: None, crash: Some(p) }, SW_FROM),
                ("one operation of the put back failing", Fault { alone: Some(p), crash: None }, SW_FROM),
                ("a crash in the put back, the next start a later version's", Fault { alone: None, crash: Some(p) }, "0.1592.0"),
            ] {
                let (_dir, root, updates, moved_in) = ready_for_put_back(j);
                faulted(&root, &updates, SW_FROM, &held_to, f);
                sweep_start(&root, &updates, next, &held_to);
                sweep_start(&root, &updates, SW_FROM, &held_to);
                if let Err(e) = rolled_back_ok(&root, &updates, moved_in) {
                    panic!("after the first start's lone failure at {j}, {what} {f:?}: {e}");
                }
            }
        }
    }
}

/// A phone holding a.bin of its release, and a release of files only staged for its program (a.bin
/// replaced, b.bin added), its hold read freshly when `gated`.
fn phone_folder(gated: bool) -> (humanity_core::test_temp::TempPath, PathBuf, PathBuf) {
    let dir = humanity_core::test_temp::dir("data_sync_phone_sweep");
    let (root, updates) = (dir.path().join("root"), dir.path().join("updates"));
    write(&root, "data/a.bin", OLD_A);
    let staging = staging_dir(&updates, "0.1591.5");
    write(&staging.join(FILES_DIR), "data/a.bin", NEW_A);
    write(&staging.join(FILES_DIR), "data/b.bin", NEW_B);
    let files = vec![listed("data/a.bin", NEW_A), listed("data/b.bin", NEW_B)];
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: "0.1591.5".into(), program: SW_TO.into(), files, keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
    if gated {
        mark_gated(&updates, "0.1591.5", now_secs());
    }
    (dir, root, updates)
}

fn phone_start(root: &Path, updates: &Path) -> Commit {
    start(updates, root, SW_TO, &at_start())
}

/// The phone after the release of files only moved in: its files, noted as the release its files are of
/// (DATA_VERSION_NAME), no record or copies (a desktop's), the staging folder gone, nothing left over.
fn phone_ok(root: &Path, updates: &Path) -> Result<(), String> {
    want(root, "data/a.bin", NEW_A)?;
    want(root, "data/b.bin", NEW_B)?;
    if data_version(updates, SW_TO).as_deref() != Some("0.1591.5") {
        return Err(format!("the files' release is not noted: {:?}", data_version(updates, SW_TO)));
    }
    if held_of(updates).is_some() || std::fs::read_dir(updates).into_iter().flatten().flatten().any(|e| e.file_name().to_string_lossy().starts_with(REPLACED_PREFIX)) {
        return Err("a phone's move kept a desktop's record or copies".into());
    }
    if staging_dir(updates, "0.1591.5").exists() {
        return Err("the staging folder stayed".into());
    }
    no_leftovers(root, updates)
}

/// THE PHONE'S PATH CONVERGES TOO, AND ITS FILES-ONLY GATE HOLDS (the critic's seventh look): a release of
/// files only, its hold read freshly, moved in through the phone's real start (data_sync.rs `start`, as
/// `commit_at_start` runs it), stopped after each disk operation in turn (a crash, a lone failure, and a
/// lone failure with a crash in its undo); without a fresh read of its hold nothing moves.
///
/// Seen red 2026-11-30 with the files-only gate not asked: "a release of files only moved in without a
/// fresh read of its hold".
#[test]
fn the_phones_path_converges_and_its_gate_holds() {
    let (_dir, root, updates) = phone_folder(false);
    assert_eq!(phone_start(&root, &updates), Commit::Nothing, "a release of files only moved in without a fresh read of its hold");
    assert_eq!(read(&root, "data/a.bin").as_deref(), Some(OLD_A), "a release of files only moved in without a fresh read of its hold");
    let ops = ops_of(
        || phone_folder(true),
        |root, updates| {
            phone_start(root, updates);
        },
    );
    assert!(ops > 4, "the phone's move took only {ops} disk operations");
    for n in 1..=ops + 1 {
        let mut faults = vec![Fault { alone: None, crash: Some(n) }, Fault { alone: Some(n), crash: None }];
        faults.extend((n + 1..=n + 8).map(|m| Fault { alone: Some(n), crash: Some(m) }));
        for f in faults {
            let (_dir, root, updates) = phone_folder(true);
            fault(Some(f));
            phone_start(&root, &updates);
            fault(None);
            phone_start(&root, &updates);
            phone_start(&root, &updates);
            if let Err(e) = phone_ok(&root, &updates) {
                panic!("the phone's start {f:?}: {e}");
            }
        }
    }
}

/// ONLY ONE STAGING FOLDER IS EVER IN PLAY (the critic's seventh look: an older finished move, finished
/// after a newer one, undid it; a newer move over an older unfinished one lost the person's edit): making
/// room for a release discards a folder that only waits, and refuses while one has begun moving (its
/// moving, moved or dropping mark), its own release's included; staging then makes no second folder. A waiting folder whose removal fails part-way is never taken for a move begun.
///
/// Seen red 2026-11-30 with no room made: "a folder that only waits stayed"; with a folder removed in
/// place: "a waiting folder removed part-way (operation 1)".
#[test]
fn only_one_staging_folder_is_ever_in_play() {
    let dir = humanity_core::test_temp::dir("data_sync_one_folder");
    let updates = dir.path().join("updates");
    let (a, b) = (sample(80), sample(81));
    let stage = |version: &str| {
        let staging = staging_dir(&updates, version);
        write(&staging.join(FILES_DIR), "data/a.bin", &a);
        write(&staging.join(FILES_DIR), "data/b.bin", &b);
        let files = vec![listed("data/a.bin", &a), listed("data/b.bin", &b)];
        write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: version.into(), program: version.into(), files, keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
        staging
    };
    let waiting = stage("0.1593.0");
    make_room(&updates, "v0.1594.0").expect("room beside a folder that only waits");
    assert!(!waiting.exists(), "a folder that only waits stayed");
    for (what, mark) in [("moving", MOVING_NAME), ("moved", MOVED_NAME), ("dropping", DROPPING_NAME)] {
        let begun = stage("0.1593.1");
        write_whole(&begun.join(mark), b"0.1593.1").unwrap();
        assert!(make_room(&updates, "v0.1594.0").is_err(), "room was made beside a move begun ({what})");
        assert!(make_room(&updates, "v0.1593.1").is_err(), "its own release staged on into a move begun ({what})");
        let next = staging_dir(&updates, "0.1594.0");
        let got = stage_keeping("v0.1594.0", "0.1594.0", &[listed("data/a.bin", &a)], &[], None, &next, &["http://127.0.0.1:9"], &mut |_| true);
        assert!(got.is_err() && !next.exists(), "a second staging folder came to be beside a move begun ({what})");
        assert!(begun.exists(), "the begun folder was removed ({what})");
        discard_folder(&begun).unwrap();
    }
    // A waiting folder for the running program, its removal failing at each operation in turn: the next
    // start moves it in whole, or nothing of it.
    for n in 1..=2 {
        let (_dir, root, updates) = sweep_folder();
        fault(Some(Fault { alone: Some(n), crash: None }));
        let _ = make_room(&updates, "v0.1592.0");
        fault(None);
        sweep_start(&root, &updates, SW_TO, &nothing_held);
        sweep_start(&root, &updates, SW_TO, &nothing_held);
        if let Err(e) = moved_ok(&root, &updates, NEW_A).or_else(|m| untouched_ok(&root, &updates).map_err(|u| format!("{m}; nor untouched: {u}"))) {
            panic!("a waiting folder removed part-way (operation {n}): {e}");
        }
    }
}

/// A FOLDER IS REMOVED WHOLE (the critic's seventh look: a removal held up by an open file deleted the
/// moved mark and left the ready mark, and the next start took a finished move for one begun): a removal
/// that fails leaves the folder whole or gone, never half; the half-deleted trash is never read and goes
/// at the next start.
///
/// Seen red 2026-11-30 with the folder removed in place: "the staging folder was left half deleted
/// (operation 1)".
#[test]
fn a_folder_is_removed_whole() {
    let dir = humanity_core::test_temp::dir("data_sync_whole_removal");
    let updates = dir.path().join("updates");
    let staging = updates.join("data-0.1595.0");
    let fill = || {
        write(&staging.join(FILES_DIR), "data/a.bin", b"a");
        write(&staging, MOVED_NAME, b"0.1595.0");
        write(&staging, READY_NAME, b"{}");
    };
    let whole = || staging.join(MOVED_NAME).is_file() && staging.join(READY_NAME).is_file() && staging.join(FILES_DIR).join("data/a.bin").is_file();
    for n in 1..=2 {
        fill();
        fault(Some(Fault { alone: Some(n), crash: None }));
        let _ = discard_folder(&staging);
        fault(None);
        assert!(whole() || !staging.exists(), "the staging folder was left half deleted (operation {n})");
        let _ = discard_folder(&staging);
    }
    remove_trash(&updates);
    assert_eq!(std::fs::read_dir(&updates).unwrap().count(), 0, "the trash stayed after the next start");
}

/// A DROPPED FOLDER IS NEVER TAKEN FOR A MOVE (the critic's seventh look: a folder dropped after a staged
/// file stopped matching its hash was removed part-way, its ready mark left, and the next start "finished"
/// a move that never happened, its record naming b.bin, which never came): with the removal stopped after
/// each operation in turn, the next starts leave the folder as it was.
///
/// Seen red 2026-11-30 with the folder removed in place: "a dropped folder Fault { alone: None, crash:
/// Some(3) }: the record is not as it was".
#[test]
fn a_dropped_folder_is_never_taken_for_a_move() {
    let broken = || {
        let (dir, root, updates) = sweep_folder();
        write(&staging_dir(&updates, SW_TO).join(FILES_DIR), "data/b.bin", b"not the release's b");
        (dir, root, updates)
    };
    let ops = ops_of(broken, |root, updates| {
        sweep_start(root, updates, SW_TO, &nothing_held);
    });
    for n in 1..=ops + 1 {
        for f in [Fault { alone: None, crash: Some(n) }, Fault { alone: Some(n), crash: None }] {
            let (_dir, root, updates) = broken();
            faulted(&root, &updates, SW_TO, &nothing_held, f);
            sweep_start(&root, &updates, SW_TO, &nothing_held);
            sweep_start(&root, &updates, SW_TO, &nothing_held);
            let ok = || -> Result<(), String> {
                want(&root, "data/a.bin", OLD_A)?;
                want(&root, "data/c.bin", EDIT_C)?;
                if root.join("data/b.bin").exists() {
                    return Err("b.bin came".into());
                }
                if held_of(&updates) != Some(sweep_record()) {
                    return Err(format!("the record is not as it was: {:?}", held_of(&updates)));
                }
                if staging_dir(&updates, SW_TO).exists() {
                    return Err("the dropped folder stayed".into());
                }
                no_leftovers(&root, &updates)
            };
            if let Err(e) = ok() {
                panic!("a dropped folder {f:?}: {e}");
            }
        }
    }
}

/// COPIES LEFT FROM A FINISHED PUT BACK ARE NEVER TAKEN FOR A NEW MOVE'S (the critic's sixth and seventh
/// looks): v0.1591.0 is put back, its record of what it changed removed first, but its copies folder stays
/// (its removal failed); the person removes a.bin; the same release moves in again, a.bin now added; a
/// second roll back removes a.bin again, never leaving the release's copy because old copies said
/// "replaced".
///
/// Seen red 2026-11-30 with the record left in the copies folder: "a.bin stayed after the second roll
/// back".
#[test]
fn copies_left_from_a_finished_put_back_are_never_taken_for_a_new_move() {
    let moved_and_marked = || {
        let (dir, root, updates) = sweep_folder();
        sweep_start(&root, &updates, SW_TO, &nothing_held);
        mark_put_back(&updates, SW_TO);
        (dir, root, updates)
    };
    let ops = ops_of(moved_and_marked, |root, updates| {
        sweep_start(root, updates, SW_FROM, &held_to);
    });
    let copies_left = |updates: &Path| !put_back_pending(updates) && updates.join(format!("{REPLACED_PREFIX}{SW_TO}")).is_dir();
    let (_dir, root, updates) = (1..=ops)
        .rev()
        .find_map(|k| {
            let (dir, root, updates) = moved_and_marked();
            faulted(&root, &updates, SW_FROM, &held_to, Fault { alone: Some(k), crash: None });
            copies_left(&updates).then_some((dir, root, updates))
        })
        .expect("no failure leaves a finished put back's copies folder: the test tests nothing");
    want(&root, "data/a.bin", OLD_A).unwrap();
    // The person removes a.bin; the same release moves in again (a.bin added now), then is rolled back.
    std::fs::remove_file(root.join("data/a.bin")).unwrap();
    stage_sweep(&updates);
    sweep_start(&root, &updates, SW_TO, &nothing_held);
    want(&root, "data/a.bin", NEW_A).unwrap();
    mark_put_back(&updates, SW_TO);
    sweep_start(&root, &updates, SW_FROM, &held_to);
    assert!(!root.join("data/a.bin").exists(), "a.bin stayed after the second roll back");
    want(&root, "data/c.bin", EDIT_C).unwrap();
}

/// A SECOND MOVE OF THE SAME RELEASE IS ROLLED BACK WITH THE FIRST (the world files its first download
/// left out, updater.rs `download_left_out`, are a second move of the release): the record of the folder
/// names what both wrote, and a roll back puts back what each replaced and removes what each added.
///
/// Seen red 2026-11-29 with each move's copies told apart by an id: "a.bin is \"a of v0.1591.0\"" after
/// the roll back (the second move had dropped the first one's copies).
#[test]
fn a_second_move_of_a_release_is_rolled_back_with_the_first() {
    let (_dir, root, updates) = sweep_folder();
    sweep_start(&root, &updates, SW_TO, &nothing_held);
    let e: &[u8] = b"e of v0.1591.0";
    let staging = staging_dir(&updates, SW_TO);
    write(&staging.join(FILES_DIR), "data/e.bin", e);
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&Ready { version: SW_TO.into(), program: SW_TO.into(), files: vec![listed("data/e.bin", e)], keep_edits: Vec::new(), planned_against: None }).unwrap()).unwrap();
    sweep_start(&root, &updates, SW_TO, &nothing_held);
    want(&root, "data/e.bin", e).unwrap();
    let held = held_of(&updates).unwrap();
    for (rel, bytes) in [("data/a.bin", NEW_A), ("data/b.bin", NEW_B), ("data/c.bin", NEW_C), ("data/e.bin", e)] {
        assert_eq!(held.files.get(rel), Some(&sha256_hex(bytes)), "the record does not name what the moves wrote at {rel}");
    }
    mark_put_back(&updates, SW_TO);
    sweep_start(&root, &updates, SW_FROM, &held_to);
    rolled_back_ok(&root, &updates, false).unwrap();
    assert!(!root.join("data/e.bin").exists(), "e.bin, which the second move added, stayed");
}

/// A COPY KEPT FOR THE PERSON NEVER GOES OVER ONE KEPT BEFORE (the critic's seventh look): a put back keeps
/// the person's edit of b.bin beside an earlier kept copy of the same path, both whole.
///
/// Seen red 2026-11-30 with a kept copy written over: "the earlier kept copy was lost".
#[test]
fn a_copy_kept_for_the_person_never_goes_over_one_kept_before() {
    let (_dir, root, updates) = sweep_folder();
    sweep_start(&root, &updates, SW_TO, &nothing_held);
    std::fs::write(root.join("data/b.bin"), LATER_B).unwrap();
    let kept = root.join(format!("{KEPT_EDITS_DIR}/v{SW_TO}-put-back/data"));
    write(&kept, "b.bin", b"an earlier kept b");
    mark_put_back(&updates, SW_TO);
    sweep_start(&root, &updates, SW_FROM, &held_to);
    assert_eq!(read(&kept, "b.bin").as_deref(), Some(&b"an earlier kept b"[..]), "the earlier kept copy was lost");
    assert_eq!(read(&kept, "b.bin.1").as_deref(), Some(LATER_B), "the person's b was not kept beside it");
}

/// A FINISHED MOVE WHOSE STAGING FOLDER STAYED IS NEVER UNDONE (the critic's sixth look): the folder's
/// removal failed, the person edited one moved file, and the next start finishes the move: the person's
/// edit stays, every other file stays the release's.
///
/// Seen red 2026-11-29 against the move before the sixth look: "b.bin went with the undone move".
#[test]
fn a_finished_move_whose_folder_stayed_is_never_undone() {
    let (_dir, root, updates) = sweep_folder();
    // The staging folder's removal is the move's last two operations: its rename to the trash, then the
    // trash's deletion. The rename fails.
    faulted(&root, &updates, SW_TO, &nothing_held, Fault { alone: Some(move_ops() - 1), crash: None });
    assert!(staging_dir(&updates, SW_TO).join(MOVED_NAME).is_file(), "the sweep's last operations are not the staging folder's removal");
    std::fs::write(root.join("data/a.bin"), LATER_A).unwrap();
    sweep_start(&root, &updates, SW_TO, &nothing_held);
    assert_eq!(read(&root, "data/b.bin").as_deref(), Some(NEW_B), "b.bin went with the undone move");
    moved_ok(&root, &updates, LATER_A).unwrap();
}

// THE STATES THE SEVENTH LOOK'S SWEEP NEVER BUILT (2026-11-30, the critic's eighth look): a fault sweep proves
// only the states its fixture reaches, and every failure the eighth look found sat in one it never built:
// two stagings at once, a ready folder missing a staged file with no mark of a move, a newer release staged
// before a roll back's mark, a mark or record whose bytes were lost after its rename, a copy beside a place
// from before the move, and a phone's discard of a held release in the middle of its move. Each test below
// builds one of those states and drives the real start through it, stopped after each operation in turn.

const NEWER: &str = "0.1592.0";
const NEWER_A: &[u8] = b"a of v0.1592.0";
const STALE_A: &[u8] = b"an a.bin copy from long before this move";

/// Every file's bytes under `dir`.
fn every_bytes(dir: &Path) -> Vec<Vec<u8>> {
    files_ending(dir, "").into_iter().filter_map(|p| std::fs::read(p).ok()).collect()
}

/// NOTHING THE PERSON HAD IS LOST: v0.1590.0's a.bin and d.bin and the person's c.bin are each somewhere in
/// the folder or the updates folder (in their place, a copy kept, or a copy beside the place).
fn nothing_lost(root: &Path, updates: &Path) -> Result<(), String> {
    let mut all = every_bytes(root);
    all.extend(every_bytes(updates));
    for (what, bytes) in [("v0.1590.0's a.bin", OLD_A), ("the person's c.bin", EDIT_C), ("v0.1590.0's d.bin", OLD_D)] {
        if !all.iter().any(|b| b == bytes) {
            return Err(format!("{what} is lost"));
        }
    }
    Ok(())
}

/// Whether a start told the line it stopped at a record it cannot read (data_sync.rs `stuck`).
fn stuck_noted(updates: &Path) -> bool {
    std::fs::read_to_string(updates.join(UNFINISHED_NAME)).is_ok_and(|t| t.contains("cannot be read"))
}

fn gone(dir: &Path, what: &str) -> Result<(), String> {
    if dir.exists() {
        return Err(format!("{what} stayed"));
    }
    Ok(())
}

/// A READY FOLDER MISSING A STAGED FILE IS NEVER MOVED IN (the eighth look's finding 3): v0.1591.0 staged and
/// marked ready, then b.bin gone from its staging folder with no mark of a move begun (a second staging made
/// room by removing the folder between two of its files, which the staging lock now stops too). Nothing of a
/// move that has not begun has left its place, so the folder is broken: the start drops it and moves
/// nothing, stopped after each of its operations in turn (a crash; one failing alone).
///
/// Seen red 2026-11-30 with the fix taken out (87266c05c's rule): "a ready folder missing b.bin Fault { alone: None, crash: Some(1) }:
/// data/a.bin is Some(\"a of v0.1591.0\")" (b.bin counted as moved by an earlier start, the rest moved in,
/// and the record named b.bin as written).
#[test]
fn a_ready_folder_missing_a_staged_file_is_never_moved_in() {
    let broken = || {
        let (dir, root, updates) = sweep_folder();
        std::fs::remove_file(staging_dir(&updates, SW_TO).join(FILES_DIR).join("data/b.bin")).unwrap();
        (dir, root, updates)
    };
    let ops = ops_of(broken, |root, updates| {
        sweep_start(root, updates, SW_TO, &nothing_held);
    });
    for n in 1..=ops + 1 {
        for f in [Fault { alone: None, crash: Some(n) }, Fault { alone: Some(n), crash: None }] {
            let (_dir, root, updates) = broken();
            faulted(&root, &updates, SW_TO, &nothing_held, f);
            sweep_start(&root, &updates, SW_TO, &nothing_held);
            sweep_start(&root, &updates, SW_TO, &nothing_held);
            if let Err(e) = untouched_ok(&root, &updates).and_then(|()| gone(&staging_dir(&updates, SW_TO), "the broken folder")) {
                panic!("a ready folder missing b.bin {f:?}: {e}");
            }
        }
    }
}

/// v0.1591.0 moved in, a newer release (v0.1592.0, a.bin changed) staged against the folder it left, its
/// plan stamped with what the updates had written then; then v0.1591.0 held and rolled back (its mark).
fn staged_before_roll_back() -> (humanity_core::test_temp::TempPath, PathBuf, PathBuf) {
    let (dir, root, updates) = sweep_folder();
    sweep_start(&root, &updates, SW_TO, &nothing_held);
    let staging = staging_dir(&updates, NEWER);
    write(&staging.join(FILES_DIR), "data/a.bin", NEWER_A);
    let planned_against = Some(held_stamp(&held_of(&updates).expect("the record after the move")));
    let ready = Ready { version: NEWER.into(), program: NEWER.into(), files: vec![listed("data/a.bin", NEWER_A)], keep_edits: Vec::new(), planned_against };
    write_whole(&staging.join(READY_NAME), &serde_json::to_vec(&ready).unwrap()).unwrap();
    mark_put_back(&updates, SW_TO);
    (dir, root, updates)
}

/// A NEWER RELEASE STAGED BEFORE A ROLL BACK NEVER MOVES IN (the eighth look's finding 2: a fixed release
/// downloading while the held one was rolled back moved in over the files put back, planned against the
/// held version's folder; and with the put back stopped part-way its move went on and removed the copies the
/// put back still needed). The newer release's start puts the held version's files back, stopped after each
/// of its operations in turn, and nothing moves while that is not done; once it is, the newer release's
/// files, planned against a folder that is no longer there, are dropped, and the line is told. Everything is
/// as before the held version.
///
/// Seen red 2026-11-30 with the stamp's check taken out: "a crash at 1 of the newer release's start:
/// data/a.bin is Some(\"a of v0.1592.0\")"; with "nothing moves while a put back is pending" taken out: "one
/// operation failing alone at 1 of the newer release's start: a.bin, put back already, was taken for the
/// person's edit".
#[test]
fn a_newer_release_staged_before_a_roll_back_never_moves_in() {
    let ops = ops_of(staged_before_roll_back, |root, updates| {
        sweep_start(root, updates, NEWER, &held_to);
    });
    assert!(ops > 4, "the put back took only {ops} disk operations");
    for p in 1..=ops + 1 {
        for (what, f) in [("a crash at", Fault { alone: None, crash: Some(p) }), ("one operation failing alone at", Fault { alone: Some(p), crash: None })] {
            let (_dir, root, updates) = staged_before_roll_back();
            faulted(&root, &updates, NEWER, &held_to, f);
            sweep_start(&root, &updates, NEWER, &held_to);
            sweep_start(&root, &updates, NEWER, &held_to);
            if let Err(e) = rolled_back_ok(&root, &updates, false).and_then(|()| gone(&staging_dir(&updates, NEWER), "the newer release's folder")) {
                panic!("{what} {p:?} of the newer release's start: {e}");
            }
        }
    }
    let (_dir, root, updates) = staged_before_roll_back();
    sweep_start(&root, &updates, NEWER, &held_to);
    assert!(take_unfinished(&updates).is_some_and(|w| w.contains("held version")), "the line was not told the newer release's files were dropped");
}

/// NO COPIES GO WHILE A PUT BACK IS MARKED (the eighth look's finding 2): a move's step that removes other
/// releases' copies leaves them while a roll back's mark says they are still to go back.
///
/// Seen red 2026-11-30 with the check taken out: "the copies a marked put back needs were removed".
#[test]
fn no_copies_go_while_a_put_back_is_marked() {
    let (_dir, root, updates) = sweep_folder();
    sweep_start(&root, &updates, SW_TO, &nothing_held);
    mark_put_back(&updates, SW_TO);
    drop_replaced_except(&updates, NEWER);
    assert!(replaced_of(&updates, SW_TO).is_some(), "the copies a marked put back needs were removed");
}

/// EVERY RECORD WRITE IS SYNCED BEFORE ITS RENAME (the eighth look's finding 4: after a power cut a rename can
/// stand while the bytes it named are lost): a record (the put-back mark among them) is written beside its
/// place, its bytes synced, then renamed, then (on the phone's Unix) its folder synced; a copy kept for the
/// person is synced before its rename too. A power cut cannot be made in a test, so this checks the order the
/// disk was asked in.
///
/// Seen red 2026-11-30 with the syncs taken out (87266c05c's write_whole): "a record was renamed into place
/// before its bytes were synced" (left: ["write", "rename"]).
#[test]
fn every_record_write_is_synced_before_its_rename() {
    let dir = humanity_core::test_temp::dir("data_sync_synced");
    let updates = dir.path().join("updates");
    std::fs::create_dir_all(&updates).unwrap();
    let synced: Vec<&str> = ["write", "sync", "rename"].into_iter().chain(cfg!(unix).then_some("sync folder")).collect();
    listen(true);
    write_whole(&updates.join("record.json"), b"{}").unwrap();
    assert_eq!(listen(false), synced, "a record was renamed into place before its bytes were synced");
    listen(true);
    mark_put_back(&updates, SW_TO);
    assert_eq!(listen(false), synced, "the put-back mark was renamed into place before its bytes were synced");
    write(dir.path(), "a.bin", b"the person's a");
    listen(true);
    copy_whole(&dir.path().join("a.bin"), &dir.path().join("kept/a.bin")).unwrap();
    assert_eq!(listen(false), ["copy", "sync", "rename"], "a kept copy was renamed into place before its bytes were synced");
}

/// Cut the file at `path` to nothing, or to half of it (its bytes lost after its rename).
fn cut(path: &Path, half: bool) {
    let bytes = std::fs::read(path).unwrap();
    std::fs::write(path, if half { &bytes[..bytes.len() / 2] } else { &[][..] }).unwrap();
}

/// A RECORD CUT SHORT STOPS THE UPDATER AND LOSES NOTHING (the eighth look's finding 4: an emptied record of
/// what a move replaced was taken for none and its copies discarded; an emptied put-back mark read as version
/// "", found nothing to put back and went; an unreadable ready mark of a folder that began moving was removed
/// with it, leaving copies beside their places). Synced writes keep a power cut from doing this now, so only
/// damage from outside can; still, after a crash at each operation of a move, each record there (the ready
/// mark, what the move replaced, what the folder holds) is cut to nothing or to half, and the next starts
/// either finish (moved in, or nothing of it) or stop and tell the line, never losing the person's files; an
/// unreadable record of what the folder holds is replaced by a fresh one, the person's files kept as copies
/// when an update replaces them. A roll back whose mark or record of what the move replaced is cut short
/// stops, its mark staying, and the line is told.
///
/// Seen red 2026-11-30 with the fixes taken out (87266c05c's handling): "the ready mark cut short (empty)
/// after a crash at 4: data/a.bin is None; nor untouched: data/a.bin is None" (the begun folder removed, a.bin
/// left beside its place).
#[test]
fn a_record_cut_short_stops_and_loses_nothing() {
    let move_ops = move_ops();
    let records = |updates: &Path| [("the ready mark", staging_dir(updates, SW_TO).join(READY_NAME)), ("what the move replaced", updates.join(format!("{REPLACED_PREFIX}{SW_TO}")).join(REPLACED_NAME)), ("what the folder holds", updates.join(HELD_NAME))];
    let mut cuts = [0usize; 3];
    for n in 1..=move_ops + 1 {
        for (i, half) in (0..3).flat_map(|i| [(i, false), (i, true)]) {
            let (_dir, root, updates) = sweep_folder();
            faulted(&root, &updates, SW_TO, &nothing_held, Fault { alone: None, crash: Some(n) });
            let (what, path) = records(&updates)[i].clone();
            if !path.is_file() {
                continue;
            }
            // A move whose staging folder already went is finished: nothing reads what it replaced until a
            // put back (below) or the next release's move, which removes those copies unread.
            let finished = !staging_dir(&updates, SW_TO).exists();
            cuts[i] += 1;
            cut(&path, half);
            sweep_start(&root, &updates, SW_TO, &nothing_held);
            sweep_start(&root, &updates, SW_TO, &nothing_held);
            let settled = || moved_ok(&root, &updates, NEW_A).or_else(|m| untouched_ok(&root, &updates).map_err(|u| format!("{m}; nor untouched: {u}")));
            let ok = nothing_lost(&root, &updates).and_then(|()| if i == 2 || (i == 1 && finished) || stuck_noted(&updates) { Ok(()) } else { settled() });
            if let Err(e) = ok {
                panic!("{what} cut short ({}) after a crash at {n}: {e}", if half { "half" } else { "empty" });
            }
        }
    }
    assert!(cuts.iter().all(|&c| c > 0), "some record was never there to cut: {cuts:?}");
    for (what, mark, half) in [("the put-back mark", true, false), ("the put-back mark", true, true), ("what the move replaced", false, false), ("what the move replaced", false, true)] {
        let (_dir, root, updates) = sweep_folder();
        sweep_start(&root, &updates, SW_TO, &nothing_held);
        mark_put_back(&updates, SW_TO);
        cut(&if mark { updates.join(PUT_BACK_NAME) } else { updates.join(format!("{REPLACED_PREFIX}{SW_TO}")).join(REPLACED_NAME) }, half);
        sweep_start(&root, &updates, SW_FROM, &held_to);
        sweep_start(&root, &updates, SW_FROM, &held_to);
        let how = if half { "half" } else { "empty" };
        assert!(put_back_pending(&updates), "{what} cut short ({how}) was taken for none: the mark went");
        assert!(stuck_noted(&updates), "{what} cut short ({how}): the line was not told");
        nothing_lost(&root, &updates).unwrap_or_else(|e| panic!("{what} cut short ({how}): {e}"));
    }
}

/// A COPY BESIDE A PLACE FROM BEFORE THE MOVE IS KEPT (the eighth look's finding 5: a stale
/// `a.bin.hos-before-update` made the move overwrite a.bin and keep the stale copy as what it replaced, so a
/// roll back would put that back): the move, stopped after each operation in turn, keeps the older copy in
/// `kept-edits/v<version>-before/` before it begins, and a.bin's own bytes are the copy it replaced.
///
/// Seen red 2026-11-30 with the fix taken out (87266c05c's move): "a stale copy beside a.bin Fault { alone: None, crash: Some(1) }: the
/// copies the move replaced were not kept for a roll back".
#[test]
fn a_copy_beside_a_place_from_before_the_move_is_kept() {
    let with_stale = || {
        let (dir, root, updates) = sweep_folder();
        write(&root, &format!("data/a.bin{BEFORE_SUFFIX}"), STALE_A);
        (dir, root, updates)
    };
    let ops = ops_of(with_stale, |root, updates| {
        sweep_start(root, updates, SW_TO, &nothing_held);
    });
    for n in 1..=ops + 1 {
        for f in [Fault { alone: None, crash: Some(n) }, Fault { alone: Some(n), crash: None }] {
            let (_dir, root, updates) = with_stale();
            faulted(&root, &updates, SW_TO, &nothing_held, f);
            sweep_start(&root, &updates, SW_TO, &nothing_held);
            sweep_start(&root, &updates, SW_TO, &nothing_held);
            let kept = want(&root, &format!("{KEPT_EDITS_DIR}/v{SW_TO}-before/data/a.bin"), STALE_A).map_err(|e| format!("the older copy was not kept: {e}"));
            if let Err(e) = moved_ok(&root, &updates, NEW_A).and(kept) {
                panic!("a stale copy beside a.bin {f:?}: {e}");
            }
        }
    }
}

fn held_phone_release(v: &str) -> bool {
    v.trim_start_matches('v') == "0.1591.5"
}

/// A HELD PHONE RELEASE DISCARDED IN THE MIDDLE OF ITS MOVE CONVERGES (the eighth look's finding 6: the
/// phone's discard deleted the staging folder file by file whatever its state): the phone's start stops
/// after each operation in turn, the release is then found held (phone.rs `discard`), and the next starts
/// with the hold kept leave the phone's files whole: as before the release, or (a move that had finished)
/// the release's, never a place empty or a copy left beside it.
///
/// Seen red 2026-11-30 with 87266c05c's discard (deleted whole, whatever its state): "the phone's start stopped
/// at 4, then the release held: data/a.bin is None".
#[test]
fn a_held_phone_release_discarded_mid_move_converges() {
    let ops = ops_of(
        || phone_folder(true),
        |root, updates| {
            phone_start(root, updates);
        },
    );
    let mut begun_seen = 0;
    for n in 1..=ops + 1 {
        let (_dir, root, updates) = phone_folder(true);
        fault(Some(Fault { alone: None, crash: Some(n) }));
        phone_start(&root, &updates);
        fault(None);
        let staging = staging_dir(&updates, "0.1591.5");
        begun_seen += usize::from(staging.join(MOVING_NAME).is_file());
        crate::updater::phone::discard_in(&updates, "0.1591.5");
        for _ in 0..2 {
            start(&updates, &root, SW_TO, &AtStart { held: &held_phone_release, now: now_secs(), desktop: false });
        }
        let whole = match read(&root, "data/a.bin").as_deref() {
            Some(a) if a == OLD_A => if root.join("data/b.bin").exists() { Err("b.bin of the held release stayed".to_string()) } else { Ok(()) },
            Some(a) if a == NEW_A => want(&root, "data/b.bin", NEW_B),
            got => Err(format!("data/a.bin is {:?}", got.map(|b| String::from_utf8_lossy(b).to_string()))),
        };
        if let Err(e) = whole.and_then(|()| gone(&staging, "the held release's folder")).and_then(|()| no_leftovers(&root, &updates)) {
            panic!("the phone's start stopped at {n}, then the release held: {e}");
        }
    }
    assert!(begun_seen > 0, "no stop left the phone's move begun: the test tests nothing");
}

/// ROOM IS NEVER MADE OVER A NEWER RELEASE (the eighth look's finding 1: the files left out of an update,
/// fetched for the running version while the update's own files waited, made room by discarding those, and
/// the update ran on the older files): making room for an older release refuses beside a newer one's
/// waiting folder and leaves it whole; a newer release's room still discards an older waiting folder.
///
/// Seen red 2026-11-30 with 87266c05c's make_room: "room was made for an older release over a newer one's
/// files".
#[test]
fn room_is_never_made_over_a_newer_release() {
    let dir = humanity_core::test_temp::dir("data_sync_newer_room");
    let updates = dir.path().join("updates");
    let a = sample(82);
    let newer = staging_dir(&updates, "0.1593.0");
    write(&newer.join(FILES_DIR), "data/a.bin", &a);
    let ready = Ready { version: "0.1593.0".into(), program: "0.1593.0".into(), files: vec![listed("data/a.bin", &a)], keep_edits: Vec::new(), planned_against: None };
    write_whole(&newer.join(READY_NAME), &serde_json::to_vec(&ready).unwrap()).unwrap();
    assert!(make_room(&updates, "v0.1592.0").is_err(), "room was made for an older release over a newer one's files");
    assert!(ready_of(&newer).is_some() && newer.join(FILES_DIR).join("data/a.bin").is_file(), "the newer release's files were discarded");
    make_room(&updates, "v0.1594.0").expect("room for a newer release");
    assert!(!newer.exists(), "an older waiting folder stayed beside a newer release");
}

/// TWO STAGINGS AT ONCE LEAVE ONE WHOLE FOLDER (the eighth look's findings 1 and 3: a download by itself and
/// the person's Download on the files it left out staged at once, and one made room by removing the folder
/// the other was filling, which then came back with files missing and a ready mark listing them): v0.1593.0's
/// staging (its a.bin already staged, so it asks to go on between its two files with no file open) starts
/// v0.1594.0's staging on another thread and waits for it; with the staging lock the second waits for the
/// first instead, then makes room for itself. At the end one staging folder is left, ready, holding every
/// file it lists.
///
/// Seen red 2026-11-30 with the staging lock and the ready mark's check taken out: "two stagings at once left
/// [...data-0.1593.0, ...data-0.1594.0]: the first Ok(()), the second Ok(())".
#[test]
fn two_stagings_at_once_leave_one_whole_folder() {
    let (a, b) = (sample(90), sample(91));
    let (older, newer) = ("v0.1593.0", "v0.1594.0");
    let mut served = Vec::new();
    for tag in [older, newer] {
        served.push((leak(format!("/{tag}/data/a.bin")), a.clone()));
        served.push((leak(format!("/{tag}/data/b.bin")), b.clone()));
    }
    let server = serve(served, Mode::Ranges);
    let dir = humanity_core::test_temp::dir("data_sync_two_stagings");
    let updates = dir.path().join("updates");
    write(&staging_dir(&updates, older).join(FILES_DIR), "data/a.bin", &a);
    let files = vec![listed("data/a.bin", &a), listed("data/b.bin", &b)];
    let plan = |v: &str| Plan { files: files.clone(), file_bytes: (a.len() + b.len()) as u64, apk: None, program: v.trim_start_matches('v').into() };
    let base = server.base.clone();
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    let mut second = None;
    let first = download_with(&plan(older), older, &updates, &[&base], no_inspect, &mut |_| {
        if second.is_none() {
            let (u, p, s, tx) = (updates.clone(), plan(newer), base.clone(), done_tx.clone());
            second = Some(std::thread::spawn(move || {
                let got = download_with(&p, newer, &u, &[&s], no_inspect, &mut |_| true);
                let _ = tx.send(());
                got
            }));
            // Without the staging lock the second runs to its end here, making room by removing this folder.
            let _ = done_rx.recv_timeout(std::time::Duration::from_secs(3));
        }
        true
    });
    let second = second.expect("the first staging never asked to go on").join().unwrap();
    let folders: Vec<PathBuf> = std::fs::read_dir(&updates).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(STAGING_PREFIX) && e.path().is_dir()).map(|e| e.path()).collect();
    assert!(folders.len() <= 1, "two stagings at once left {folders:?}: the first {first:?}, the second {second:?}");
    assert!(second.is_ok(), "the second staging did not run once the first was done: {second:?}");
    let staging = staging_dir(&updates, newer);
    let ready = ready_of(&staging).expect("the newer release's folder is not ready");
    assert!(ready.files.iter().all(|f| holds(&staging.join(FILES_DIR).join(&f.path), f)), "the ready folder does not hold every file it lists");
}

/// THE READY MARK NEVER LANDS ON A FOLDER A START TOOK (the eighth look's finding 3, across copies of the app:
/// another copy's start may begin moving the folder, or move a staged file away, while its files arrive):
/// the ready mark is written under the move lock, only on a folder whose move has not begun and that holds
/// every file it lists.
///
/// Seen red 2026-11-30 with that check taken out: "the ready mark was written on a folder that began moving:
/// Ok(())".
#[test]
fn the_ready_mark_never_lands_on_a_folder_a_start_took() {
    let (a, b) = (sample(92), sample(93));
    let files = vec![listed("data/a.bin", &a), listed("data/b.bin", &b)];
    for (what, began) in [("began moving", true), ("had a staged file moved away", false)] {
        let dir = humanity_core::test_temp::dir(if began { "data_sync_ready_began" } else { "data_sync_ready_moved" });
        let staging = staging_dir(&dir.path().join("updates"), "0.1595.0");
        write(&staging.join(FILES_DIR), "data/a.bin", &a);
        write(&staging.join(FILES_DIR), "data/b.bin", &b);
        let mut calls = 0;
        let got = stage_keeping("v0.1595.0", "0.1595.0", &files, &[], None, &staging, &["http://127.0.0.1:9"], &mut |_| {
            calls += 1;
            // Another copy of the app's start, between the last file and the ready mark.
            if calls == files.len() {
                if began {
                    write(&staging, MOVING_NAME, b"0.1595.0");
                } else {
                    std::fs::remove_file(staging.join(FILES_DIR).join("data/a.bin")).unwrap();
                }
            }
            true
        });
        assert!(got.is_err() && ready_of(&staging).is_none(), "the ready mark was written on a folder that {what}: {got:?}");
    }
}

/// AN UNDO MEETING AN EDITED ADDED FILE CONVERGES (the eighth look's minor finding: an undo that left an added
/// file the person edited in place removed the moving mark, so the folder read as one that only waits with a
/// staged file gone): after a crash leaves b.bin (added by the release) moved in and the move unfinished, the
/// person edits b.bin, and each operation of the next start fails alone in turn. The person's b.bin stays;
/// the move either finishes around it or is dropped (a ready folder missing a staged file,
/// `a_ready_folder_missing_a_staged_file_is_never_moved_in`), with everything else as before it.
///
/// Not red on 87266c05c: the move finished around the edit there, an outcome this test accepts; it shows the
/// state is reached and converges now that such a folder is dropped.
#[test]
fn an_undo_meeting_an_edited_added_file_converges() {
    let move_ops = move_ops();
    let mut met = 0;
    for n in 1..=move_ops + 1 {
        for j in 1..=move_ops + 1 {
            let (_dir, root, updates) = sweep_folder();
            faulted(&root, &updates, SW_TO, &nothing_held, Fault { alone: None, crash: Some(n) });
            let staging = staging_dir(&updates, SW_TO);
            if read(&root, "data/b.bin").as_deref() != Some(NEW_B) || !staging.exists() || moved(&staging) {
                break;
            }
            met += 1;
            std::fs::write(root.join("data/b.bin"), LATER_B).unwrap();
            let then_ops = faulted(&root, &updates, SW_TO, &nothing_held, Fault { alone: Some(j), crash: None });
            sweep_start(&root, &updates, SW_TO, &nothing_held);
            sweep_start(&root, &updates, SW_TO, &nothing_held);
            let finished = || -> Result<(), String> {
                want(&root, "data/a.bin", NEW_A)?;
                want(&root, "data/c.bin", NEW_C)?;
                if held_of(&updates).and_then(|h| h.files.get("data/b.bin").cloned()) != Some(sha256_hex(NEW_B)) {
                    return Err("the record does not name what the move wrote at b.bin".into());
                }
                Ok(())
            };
            let dropped = || -> Result<(), String> {
                want(&root, "data/a.bin", OLD_A)?;
                want(&root, "data/c.bin", EDIT_C)?;
                if held_of(&updates) != Some(sweep_record()) {
                    return Err(format!("the record is not as it was: {:?}", held_of(&updates)));
                }
                Ok(())
            };
            let ok = want(&root, "data/b.bin", LATER_B)
                .and_then(|()| want(&root, "data/d.bin", OLD_D))
                .and_then(|()| finished().or_else(|f| dropped().map_err(|d| format!("{f}; nor dropped: {d}"))))
                .and_then(|()| gone(&staging, "the staging folder"))
                .and_then(|()| no_leftovers(&root, &updates));
            if let Err(e) = ok {
                panic!("a crash at {n}, the person's b.bin, then one operation failing alone at {j}: {e}");
            }
            if then_ops < j {
                break;
            }
        }
    }
    assert!(met > 0, "no crash left b.bin moved in and the move unfinished: the test tests nothing");
}
