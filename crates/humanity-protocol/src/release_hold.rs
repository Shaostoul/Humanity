//! Holding back a bad release (2026-11-28; docs/design/platforms.md, rung A2, "Holding back a bad
//! release"; docs/ai/release.md, "When a bad release ships").
//!
//! WHY: Android cannot roll an app back, and since the same day phones install updates by themselves.
//! So the project needs a way to say "this published version is bad: do not install it" that every
//! app obeys until a fixed version is out. The operator approved it on 2026-11-28 with the other
//! update improvements.
//!
//! THE STATEMENT is a small file, `release-hold.json`, uploaded beside the release's signed manifest
//! on the release it names, with `release-hold.json.sig.json` beside it: the project's release keys'
//! hybrid signature (Ed25519 and Dilithium3, both must verify, over the file's exact bytes), the same
//! scheme and the same compiled-in keys as the release manifest ([`crate::release_signature`]). So:
//! - **it cannot be forged into holding back a good release**: only the release keys make a
//!   statement that checks out, and a file that does not is ignored (and logged);
//! - **a release manifest cannot pass for a hold, nor a hold for a manifest**: each names its kind
//!   ([`KIND`] is required here; a manifest's `artifacts` is required there), so a signature over one
//!   proves nothing about the other;
//! - **a mirror cannot drop it to push the bad release**, as far as the app can see to: the app reads
//!   the hold from the release on GitHub, and remembers every statement it has checked (a later read
//!   without the file un-holds nothing); only a NEWER signed statement (a later `issued_at`) lifts a
//!   hold, for a release held by mistake. The app also waits for a hold it has seen listed before
//!   installing anything by itself. What no file can stop: someone who controls every place the app
//!   reads, withholding a hold from a phone that never saw it (written down in platforms.md).
//!
//! What is here: the file's shape and [`check_release_hold_with`] (the signatures, the kind, a plain
//! version, a reason short enough to show). Nothing here touches a file, the network or a clock; the
//! signing is the app's (src/release_update.rs `sign_release_hold`), the reading the updater's
//! (src/updater/hold.rs).

use serde::{Deserialize, Serialize};

use crate::release_signature::{is_plain_version, verify_manifest_bytes_with, ManifestSignature, SigningPubkeys};

/// The statement's file name on a release, and its signature's.
pub const HOLD_NAME: &str = "release-hold.json";
pub const HOLD_SIG_NAME: &str = "release-hold.json.sig.json";

/// The kind every statement names (domain separation from the release manifest, signed with the same
/// keys). Bump the suffix if the shape's meaning ever changes.
pub const KIND: &str = "hos-release-hold-v1";

/// The most bytes a statement may be: a version, a reason and a time.
pub const HOLD_MAX_BYTES: usize = 4 * 1024;

/// The longest reason shown, in characters: a sentence or two on the update line.
pub const REASON_MAX_CHARS: usize = 300;

/// A signed statement about one published release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseHold {
    /// Always [`KIND`].
    pub kind: String,
    /// The release it is about, digits and dots ("0.1575.0", no `v`).
    pub version: String,
    /// True: held back, no app installs it. False: a hold lifted (it was held by mistake).
    pub held: bool,
    /// Why, in plain words for the update line; may be empty.
    #[serde(default)]
    pub reason: String,
    /// When it was made, in seconds since 1970 (UTC), by the machine that signed it: of two
    /// statements about one release, the later one counts.
    pub issued_at: u64,
}

impl ReleaseHold {
    /// A new statement: `held` (or lifted), with `reason`, made at `issued_at`.
    pub fn new(version: &str, held: bool, reason: &str, issued_at: u64) -> Self {
        Self { kind: KIND.to_string(), version: version.trim_start_matches('v').to_string(), held, reason: reason.trim().to_string(), issued_at }
    }
}

/// Whether `reason` may be shown as it is: at most [`REASON_MAX_CHARS`] characters, no control
/// characters (a line break or an escape code has no place on the update line).
pub fn plain_reason(reason: &str) -> bool {
    reason.chars().count() <= REASON_MAX_CHARS && !reason.chars().any(char::is_control)
}

/// The statement in `bytes`, when `sig_json` is the release keys' signature over exactly them (both
/// halves verify against `pubs`), it names [`KIND`], a plain version and a plain reason. Anything
/// else is refused, with why.
pub fn check_release_hold_with(bytes: &[u8], sig_json: &[u8], pubs: &SigningPubkeys) -> Result<ReleaseHold, String> {
    if !pubs.is_provisioned() {
        return Err("this build has no release keys compiled in, so it cannot check a hold".into());
    }
    if bytes.len() > HOLD_MAX_BYTES {
        return Err(format!("the hold is {} bytes, more than the {HOLD_MAX_BYTES} allowed", bytes.len()));
    }
    if sig_json.len() > crate::release_signature::SIGNATURE_MAX_BYTES {
        return Err("the hold's signature file is too large".into());
    }
    let sig: ManifestSignature = serde_json::from_slice(sig_json).map_err(|e| format!("malformed signature file: {e}"))?;
    verify_manifest_bytes_with(bytes, &sig, pubs)?;
    let hold: ReleaseHold = serde_json::from_slice(bytes).map_err(|e| format!("not a release hold: {e}"))?;
    if hold.kind != KIND {
        return Err(format!("not a release hold: its kind is {:?}", hold.kind));
    }
    if !is_plain_version(&hold.version) {
        return Err(format!("the hold's version {:?} is not plain digits and dots", hold.version));
    }
    if !plain_reason(&hold.reason) {
        return Err("the hold's reason is too long or holds control characters".into());
    }
    Ok(hold)
}

/// [`check_release_hold_with`] against the release keys compiled into this build.
pub fn check_release_hold(bytes: &[u8], sig_json: &[u8]) -> Result<ReleaseHold, String> {
    check_release_hold_with(bytes, sig_json, &crate::release_signature::embedded_pubkeys())
}

#[cfg(test)]
#[path = "release_hold_tests.rs"]
mod tests;
