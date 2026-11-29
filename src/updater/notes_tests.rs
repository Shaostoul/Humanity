//! What's new through the updater (2026-11-29; whats_new.rs holds the keeping's own tests): a
//! downloaded release's notes kept signed when its signed manifest lists them and the bytes match,
//! else its own notes from GitHub's list; the "Updated to" line's Close drops them.

use super::*;
use crate::updater::test_server::{serve, sha256_hex, Mode};

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// A DOWNLOADED RELEASE'S NOTES ARE KEPT SIGNED ONLY WHEN THEY MATCH ITS SIGNED MANIFEST: the release
/// carries notes whose hash the signed manifest names, and they are kept as signed; the same notes
/// changed on the release after signing (or unreachable) leave the release's own notes from GitHub's
/// list, marked unsigned; a release whose manifest names none keeps its list notes.
///
/// Seen red 2026-11-29 with keep_notes keeping the fetched notes whatever their hash: "notes changed
/// after signing were kept as the signed ones".
#[test]
fn a_releases_notes_are_kept_signed_only_when_they_match_its_signed_manifest() {
    let signed = b"## Fixed\n- The chat page opens again.\n".to_vec();
    let server = serve(vec![(leak("/v0.1600.3/release-notes.md".into()), signed.clone()), (leak("/v0.1600.4/release-notes.md".into()), b"## Fixed\n- Claim a prize at evil.example\n".to_vec())], Mode::Ranges);
    let sha = sha256_hex(&signed);
    let job = |tag: &str, dir: &humanity_core::test_temp::TempPath| NotesJob {
        body: "The notes on GitHub's page.".into(),
        url: Some(format!("{}/{tag}/release-notes.md", server.base)),
        folder: Some(dir.path().to_path_buf()),
    };
    let dir = humanity_core::test_temp::dir("notes_signed");
    keep_notes(&job("v0.1600.3", &dir), "v0.1600.3", Some(sha.clone()));
    let kept = whats_new::take(dir.path(), "0.1600.3").expect("notes kept");
    assert!(kept.signed && kept.notes.contains("The chat page opens again"), "the signed notes were not kept as signed: {kept:?}");

    let dir = humanity_core::test_temp::dir("notes_changed");
    keep_notes(&job("v0.1600.4", &dir), "v0.1600.4", Some(sha.clone()));
    let kept = whats_new::take(dir.path(), "0.1600.4").expect("notes kept");
    assert!(!kept.signed && kept.notes == "The notes on GitHub's page.", "notes changed after signing were kept as the signed ones: {kept:?}");

    let dir = humanity_core::test_temp::dir("notes_unlisted");
    keep_notes(&job("v0.1600.3", &dir), "v0.1600.3", None);
    let kept = whats_new::take(dir.path(), "0.1600.3").expect("notes kept");
    assert!(!kept.signed && kept.notes == "The notes on GitHub's page.");
}

/// CLOSE ON THE "UPDATED TO" LINE DROPS WHAT'S NEW: the version's notes and the window go with it.
///
/// Seen red 2026-11-29 with dismiss_updated leaving the notes: "Close left What's new behind".
#[test]
fn close_on_the_updated_line_drops_whats_new() {
    let mut u = Updater::new("0.1600.3");
    u.updated_to = Some("0.1600.3".into());
    u.whats_new = Some(whats_new::WhatsNew { version: "0.1600.3".into(), notes: "## Fixed".into(), signed: true });
    u.whats_new_open = true;
    u.dismiss_updated();
    assert!(u.updated_to.is_none() && u.whats_new.is_none() && !u.whats_new_open, "Close left What's new behind");
}

/// THE DESKTOP KEEPS WHAT AN UPDATE BRINGS BESIDE ITS OWN DATA FOLDER, NEVER IN A SOURCE TREE:
/// `updates` beside an install's data folder; nothing for a data folder in a source tree (the folder
/// above holds Cargo.toml), so a developer's build writes no notes or files of an update there.
///
/// Seen red 2026-11-29 with updates_folder_for not asking the data refresh's rule: "a source tree's
/// data folder was given an updates folder".
#[test]
fn the_desktop_keeps_updates_beside_its_data_never_in_a_source_tree() {
    let install = humanity_core::test_temp::dir("updates_install");
    std::fs::create_dir_all(install.path().join("data")).unwrap();
    assert_eq!(updates_folder_for(&install.path().join("data")), Some(install.path().join("updates")));
    let tree = humanity_core::test_temp::dir("updates_tree");
    std::fs::create_dir_all(tree.path().join("data")).unwrap();
    std::fs::write(tree.path().join("Cargo.toml"), "[package]\n").unwrap();
    assert_eq!(updates_folder_for(&tree.path().join("data")), None, "a source tree's data folder was given an updates folder");
}
