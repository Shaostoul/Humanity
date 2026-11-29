//! Holding back a bad release (release_hold.rs, 2026-11-28).

use super::*;
use crate::release_signature::{ManifestSignature, SigningPubkeys, HYBRID_ALG};
use base64::Engine;

/// Test keys (a fixed seed, as release_signature_tests.rs signs) and a signer over them.
fn keys(seed: u8) -> (SigningPubkeys, impl Fn(&[u8]) -> Vec<u8>) {
    let ed = ed25519_dalek::SigningKey::from_bytes(&[seed; 32]);
    let dil = crate::pq_crypto::DilithiumKeypair::from_seed(&[seed.wrapping_add(2); 32]);
    let pubs = SigningPubkeys { ed25519: hex::encode(ed.verifying_key().as_bytes()), dilithium: hex::encode(dil.public_key()) };
    let sign = move |bytes: &[u8]| {
        let b64 = base64::engine::general_purpose::STANDARD;
        let sig = ManifestSignature {
            alg: HYBRID_ALG.to_string(),
            ed25519: b64.encode(ed25519_dalek::Signer::sign(&ed, bytes).to_bytes()),
            dilithium: b64.encode(dil.sign(bytes)),
        };
        serde_json::to_vec(&sig).unwrap()
    };
    (pubs, sign)
}

/// A HOLD CHECKS OUT ONLY WHEN THE RELEASE KEYS SIGNED IT: the project's statement reads back as it was
/// made; one signed by other keys, one changed after signing, and one checked by a build without keys
/// are refused, so nobody without the release keys can hold back a good release.
///
/// Seen red 2026-11-28 with the signature check skipped in check_release_hold_with: "a hold signed by
/// other keys held a release".
#[test]
fn a_hold_checks_out_only_when_the_release_keys_signed_it() {
    let (pubs, sign) = keys(7);
    let (_, sign_other) = keys(40);
    let hold = ReleaseHold::new("v0.1575.0", true, "The chat page closes on start.", 1_764_400_000);
    let bytes = serde_json::to_vec(&hold).unwrap();
    assert_eq!(hold.version, "0.1575.0", "the version is kept without its v");
    assert_eq!(check_release_hold_with(&bytes, &sign(&bytes), &pubs), Ok(hold.clone()));
    assert!(check_release_hold_with(&bytes, &sign_other(&bytes), &pubs).is_err(), "a hold signed by other keys held a release");
    let mut changed = bytes.clone();
    let at = changed.windows(4).position(|w| w == b"1575").unwrap();
    changed[at + 3] = b'6';
    assert!(check_release_hold_with(&changed, &sign(&bytes), &pubs).is_err(), "a hold changed after signing held another release");
    assert!(check_release_hold_with(&bytes, &sign(&bytes), &SigningPubkeys::default()).is_err(), "a build without keys trusted a hold");
}

/// A RELEASE MANIFEST CANNOT PASS FOR A HOLD, NOR A HOLD FOR A MANIFEST: both are signed with the same
/// keys, so each names its kind. A real signed manifest's pair handed in as a hold is refused, and a
/// signed hold does not read as a release manifest.
///
/// Seen red 2026-11-28 with `kind` made optional and unknown fields allowed: "a signed release manifest
/// passed for a hold".
#[test]
fn a_release_manifest_cannot_pass_for_a_hold() {
    let (pubs, sign) = keys(7);
    let manifest = br#"{"version":"0.1575.0","artifacts":[{"name":"HumanityOS-android-arm64.apk","sha256":"00","size":1}]}"#;
    assert!(check_release_hold_with(manifest, &sign(manifest), &pubs).is_err(), "a signed release manifest passed for a hold");
    let wrong_kind = br#"{"kind":"hos-something-else","version":"0.1575.0","held":true,"reason":"","issued_at":1}"#;
    assert!(check_release_hold_with(wrong_kind, &sign(wrong_kind), &pubs).is_err(), "another kind passed for a hold");
    let hold = serde_json::to_vec(&ReleaseHold::new("0.1575.0", true, "", 1)).unwrap();
    assert!(serde_json::from_slice::<crate::release_signature::ReleaseManifest>(&hold).is_err(), "a hold read as a release manifest");
}

/// WHAT A HOLD MAY SAY: a plain version, and a reason short enough for the update line with no line
/// breaks or escape codes; anything else is refused rather than shown.
#[test]
fn what_a_hold_may_say() {
    let (pubs, sign) = keys(7);
    for (version, reason) in [("0.1575.0/../x", "x"), ("latest", "x"), ("0.1575.0", "line one\nline two"), ("0.1575.0", "\u{1b}[31mred")] {
        let bytes = serde_json::to_vec(&ReleaseHold::new(version, true, reason, 1)).unwrap();
        assert!(check_release_hold_with(&bytes, &sign(&bytes), &pubs).is_err(), "a hold of {version:?} saying {reason:?} was taken");
    }
    let long = "x".repeat(REASON_MAX_CHARS + 1);
    let bytes = serde_json::to_vec(&ReleaseHold::new("0.1575.0", true, &long, 1)).unwrap();
    assert!(check_release_hold_with(&bytes, &sign(&bytes), &pubs).is_err(), "a reason too long for the line was taken");
    let lifted = serde_json::to_vec(&ReleaseHold::new("0.1575.0", false, "", 2)).unwrap();
    assert!(check_release_hold_with(&lifted, &sign(&lifted), &pubs).is_ok_and(|h| !h.held), "a lifted hold reads as lifted");
}
