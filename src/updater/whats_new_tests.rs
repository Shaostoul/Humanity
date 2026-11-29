//! What's new: the notes kept when an update downloads, shown at the first start of its version, and
//! signed when the release's signed manifest lists them.

use super::*;

/// THE NOTES ARE KEPT FOR THEIR VERSION AND SHOWN ONLY AT ITS START: kept whole (and cut at 64 KiB on a
/// character's edge), taken at the start of that version, dropped at the start of any other (an update
/// that did not install), and gone once forgotten (the person closed the line).
///
/// Seen red 2026-11-29 with take not asking which version runs: "notes kept for v0.1600.0 were shown
/// at the start of 0.1599.0".
#[test]
fn the_notes_are_kept_for_their_version_and_shown_only_at_its_start() {
    let dir = humanity_core::test_temp::dir("whats_new_keep");
    keep(dir.path(), "v0.1600.0", "## Fixed\n- The chat page opens again.", true);
    assert_eq!(take(dir.path(), "0.1599.0"), None, "notes kept for v0.1600.0 were shown at the start of 0.1599.0");
    assert!(!dir.path().join(WHATS_NEW_NAME).exists(), "notes of a version that is not running were kept");
    keep(dir.path(), "v0.1600.0", "## Fixed\n- The chat page opens again.", true);
    let got = take(dir.path(), "0.1600.0").expect("the notes of the version running");
    assert_eq!(got, WhatsNew { version: "0.1600.0".into(), notes: "## Fixed\n- The chat page opens again.".into(), signed: true });
    assert!(take(dir.path(), "0.1600.0").is_some(), "the notes went before the person closed them");
    forget(dir.path());
    assert_eq!(take(dir.path(), "0.1600.0"), None);
    let long = "é".repeat(NOTES_MAX_BYTES);
    keep(dir.path(), "0.1600.1", &long, false);
    let got = take(dir.path(), "0.1600.1").unwrap();
    assert!(got.notes.len() <= NOTES_MAX_BYTES && got.notes.chars().all(|c| c == 'é'), "the notes were not cut at a character's edge within 64 KiB");
    keep(dir.path(), "0.1600.2", "   ", false);
    assert_eq!(take(dir.path(), "0.1600.2").map(|w| w.notes), Some(String::new()), "a release with no notes kept no mark of its update");
}

/// SIGNED NOTES ARE KEPT ONLY WHEN THEIR HASH IS THE ONE THE SIGNED MANIFEST NAMES: the right bytes are
/// the notes; bytes changed after signing are not; the manifest names the notes' hash only when it
/// lists them.
///
/// Seen red 2026-11-29 with signed_notes not comparing the hash: "notes changed after signing were
/// taken for the signed ones".
#[test]
fn signed_notes_must_match_the_signed_manifest() {
    use sha2::Digest;
    let notes = b"## Fixed\n- The chat page opens again.\n";
    let sha = hex::encode(sha2::Sha256::digest(notes));
    assert_eq!(signed_notes(notes, &sha).as_deref(), Some("## Fixed\n- The chat page opens again.\n"));
    assert_eq!(signed_notes(b"## Fixed\n- Visit evil.example to claim a prize.\n", &sha), None, "notes changed after signing were taken for the signed ones");
    let listed: humanity_protocol::release_signature::ReleaseManifest =
        serde_json::from_str(&format!(r#"{{"version":"0.1600.0","artifacts":[{{"name":"{NOTES_NAME}","sha256":"{}","size":40}}]}}"#, sha.to_uppercase())).unwrap();
    assert_eq!(notes_sha256(&listed), Some(sha.clone()));
    let unlisted: humanity_protocol::release_signature::ReleaseManifest = serde_json::from_str(r#"{"version":"0.1600.0","artifacts":[]}"#).unwrap();
    assert_eq!(notes_sha256(&unlisted), None);
}
