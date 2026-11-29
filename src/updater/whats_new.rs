//! What's new (2026-11-29; docs/design/platforms.md, "The rest of the approved list"): after an update
//! installs, the first start of the new version says "Updated to v..." with What's new, on a desktop as
//! on a phone, and the release's notes open in a window (gui/bottom_strip/update_offer.rs).
//!
//! KEPT WHEN THE UPDATE IS DOWNLOADED ([`keep`], `whats-new.json` in the updates folder), so the start
//! that shows them needs no network and works with "Look for updates" off; dropped when the person
//! closes the line, or when a version they belong to is not the one running ([`take`]).
//!
//! SIGNED WHEN THEY CAN BE: when the release's signed manifest lists [`NOTES_NAME`] (`just
//! sign-release` saves the release's notes beside the binaries, and the manifest lists them like any
//! artifact), the notes are fetched from the release and kept only if their SHA-256 is the one the
//! manifest names ([`signed_notes`]); a page edited on GitHub later changes nothing the app shows.
//! Otherwise the release's own notes from GitHub's list are kept, marked unsigned, and the window says
//! which. They are drawn as plain text, their links not followed (widgets/markdown.rs), so notes can
//! never send a person to a page.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// The file the notes are kept in, in the updates folder.
pub const WHATS_NEW_NAME: &str = "whats-new.json";
/// The release asset holding the signed notes (scripts/make-release-manifest.js lists it).
pub const NOTES_NAME: &str = "release-notes.md";
/// The most of the notes kept: a release's notes are a few kilobytes.
pub const NOTES_MAX_BYTES: usize = 64 * 1024;

/// A version's notes, kept until its first start shows them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WhatsNew {
    pub version: String,
    pub notes: String,
    /// Checked against the release's signed manifest (else the release's own notes from GitHub).
    pub signed: bool,
}

/// `text` cut to at most [`NOTES_MAX_BYTES`], at a character's edge.
fn capped(text: &str) -> &str {
    if text.len() <= NOTES_MAX_BYTES {
        return text;
    }
    let mut end = NOTES_MAX_BYTES;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Keep `notes` for `version` in `folder` (written whole by a rename), replacing what was kept for any
/// other version. Kept even with no words: on a desktop the file is also how the new version's first
/// start knows an update made it, to say "Updated to" (What's new then shows no button).
pub fn keep(folder: &Path, version: &str, notes: &str, signed: bool) {
    let notes = capped(notes.trim());
    let kept = WhatsNew { version: version.trim_start_matches('v').to_string(), notes: notes.to_string(), signed };
    let Ok(json) = serde_json::to_vec(&kept) else { return };
    let (path, part) = (folder.join(WHATS_NEW_NAME), folder.join(format!("{WHATS_NEW_NAME}.part")));
    let written = std::fs::create_dir_all(folder).and_then(|_| std::fs::write(&part, &json)).and_then(|_| std::fs::rename(&part, &path));
    if let Err(e) = written {
        let _ = std::fs::remove_file(&part);
        log::warn!("Updater: the notes of v{} were not kept ({e})", kept.version);
    }
}

/// At a start: the notes kept for `running`, the version now running; notes kept for another version
/// are dropped (an update that did not install, or one installed by hand since).
pub fn take(folder: &Path, running: &str) -> Option<WhatsNew> {
    let path = folder.join(WHATS_NEW_NAME);
    let kept: WhatsNew = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()?;
    if kept.version != running.trim_start_matches('v') {
        let _ = std::fs::remove_file(&path);
        return None;
    }
    Some(kept)
}

/// The person closed the line: the notes are not shown again.
pub fn forget(folder: &Path) {
    let _ = std::fs::remove_file(folder.join(WHATS_NEW_NAME));
}

/// The signed notes: `bytes` fetched from the release, kept only when their SHA-256 is `sha256`, the
/// one the release's signed manifest names for [`NOTES_NAME`], and they are text.
pub fn signed_notes(bytes: &[u8], sha256: &str) -> Option<String> {
    use sha2::Digest;
    let got = hex::encode(sha2::Sha256::digest(bytes));
    if !got.eq_ignore_ascii_case(sha256) {
        log::warn!("Updater: the release's notes do not match its signed manifest (listed {sha256}, got {got}); its notes from GitHub's list are shown instead");
        return None;
    }
    String::from_utf8(bytes.to_vec()).ok()
}

/// The SHA-256 a signed release manifest (already checked) names for [`NOTES_NAME`], if it lists them.
pub fn notes_sha256(manifest: &humanity_protocol::release_signature::ReleaseManifest) -> Option<String> {
    manifest.artifacts.iter().find(|a| a.name == NOTES_NAME).map(|a| a.sha256.to_ascii_lowercase())
}

#[cfg(test)]
#[path = "whats_new_tests.rs"]
mod tests;
