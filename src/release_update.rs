//! Signed-release verification + signing (the supply-chain root of trust).
//!
//! WHY THIS EXISTS (security audit 2026-06-12, the CRITICAL finding): the
//! auto-updater used to install a downloaded binary after only a 1 MB size
//! check — no signature, no hash. A GitHub-account/release compromise (or a
//! wrong "Latest" pointer, cf. the v0.415 stray tag) would have been silent
//! RCE on every desktop user. This module makes the updater (and the local
//! `find_newer_exe` launcher) FAIL CLOSED unless the release is signed by the
//! operator's keys.
//!
//! SCHEME (operator-chosen): **hybrid Ed25519 + Dilithium3 (ML-DSA-65), BOTH
//! must verify.** Classical robustness from the battle-tested Ed25519 *plus*
//! post-quantum safety from the project's house PQ primitive. An attacker has
//! to break BOTH to forge a release — which also hedges against a bug in the
//! still-young ML-DSA implementations. The signing key is a DEDICATED key
//! (never the operator's personal identity seed), held passphrase-encrypted on
//! the operator's machine and used to sign LOCALLY — never in CI (the whole
//! point is to survive a CI/GitHub compromise).
//!
//! FLOW:
//!  - Operator, once:  `HumanityOS --gen-release-key`  → writes the public keys
//!    to `data/release/signing_pubkeys.json` (committed; compiled into every
//!    build) and the encrypted PRIVATE keys to a vault file (gitignored, backed
//!    up by the operator). Until this runs, the embedded pubkeys are empty and
//!    verification is SKIPPED with a loud warning (legacy behaviour) so the app
//!    keeps working during the one-time provisioning.
//!  - Operator, per release:  build a `release-manifest.json` listing each
//!    platform artifact's sha256, then `HumanityOS --sign-release <manifest>` →
//!    writes `<manifest>.sig.json` (the two signatures over the exact manifest
//!    bytes). Upload both to the GitHub release.
//!  - Client (updater / launcher): fetch the manifest + sig, verify BOTH
//!    signatures over the exact manifest bytes against the EMBEDDED pubkeys,
//!    then check the downloaded artifact's sha256 against the manifest. Any
//!    failure → abort, never execute.
//!
//! The signature covers the VERBATIM manifest bytes (not a re-serialization),
//! so there is no canonicalization-mismatch foot-gun: signer and verifier hash
//! the identical bytes.
//!
//! WHERE THE CHECK LIVES (2026-11-02): the pure verification (the file shapes, the compiled-in
//! public keys, both signatures, the downloaded binary's hash) moved down to
//! `humanity_protocol::release_signature`, so the server can check a signed pair too before the
//! website marks that release Signed (docs/design/front-door.md, section 3.1). This file keeps
//! what only the app does: the launcher's hand-off rule, the check of a local exe against its
//! sidecar (it reads files), and the operator's key generation and signing commands.

#![cfg(feature = "native")]

use serde::{Deserialize, Serialize};

use humanity_protocol::release_signature::{
    embedded_pubkeys, sha256_hex, verify_manifest_bytes, verify_manifest_bytes_with, ManifestSignature, ReleaseManifest,
    SigningPubkeys, VerifyOutcome, HYBRID_ALG,
};

fn b64() -> base64::engine::general_purpose::GeneralPurpose {
    base64::engine::general_purpose::STANDARD
}

// ── When a launch must NOT hand off to a newer local build (BUG-133) ─────────
//
// main.rs `find_newer_exe` hands a desktop launch over to a newer signed
// `v*_HumanityOS.exe` in C:\Humanity. That is right for a person double-
// clicking an old exe and wrong for a boot that is VERIFYING a binary: the
// rigs check one exe (scripts/check-fresh-exe.js, then a byte check of the
// copy they boot) and must run exactly that one. A hand-off would run another
// build while the rig reported on the one it checked; and since the newer exe
// sits outside the rig's folder, it would also leave the rig's portable
// sandbox for the operator's real installed profile.

/// Set to anything but "" or "0" and this launch stays on its own exe. Every
/// rig sets it, and so does `just launch-bg`.
pub const NO_HANDOFF_ENV: &str = "HUMANITY_NO_HANDOFF";

/// Why a launch must stay on its own exe, or None when it may hand off.
///
/// `no_handoff_env`: the value of `NO_HANDOFF_ENV`, if set.
/// `portable_marker`: a `portable.txt` sits beside the exe. A portable
/// instance keeps everything in its own folder, and handing it to an exe
/// somewhere else would quietly move it onto that exe's storage; and every rig
/// writes the marker, so a hand-rolled copy of a rig that forgot the env var
/// is covered too (the no_focus.txt lesson: an env var alone gets forgotten).
pub fn handoff_block_reason(no_handoff_env: Option<&str>, portable_marker: bool) -> Option<&'static str> {
    if portable_marker {
        return Some("portable.txt sits beside this exe (a portable instance keeps to its own folder)");
    }
    match no_handoff_env {
        Some(v) if !v.is_empty() && v != "0" => Some("HUMANITY_NO_HANDOFF is set (a rig or launch-bg boot runs exactly the exe it checked)"),
        _ => None,
    }
}

/// `handoff_block_reason` for this process: its environment, and its exe's folder.
pub fn handoff_blocked_now() -> Option<&'static str> {
    let env = std::env::var(NO_HANDOFF_ENV).ok();
    let marker = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(humanity_core::storage::PORTABLE_MARKER).exists()))
        .unwrap_or(false);
    handoff_block_reason(env.as_deref(), marker)
}

/// Verify a standalone file (e.g. a locally-archived `vX_HumanityOS.exe`)
/// against its detached sidecar `<path>.sig.json`. The signature is over the
/// file's SHA-256 hex. Returns `Verified` only if signing is provisioned AND
/// both signatures pass; `Unprovisioned` when no keys are embedded (caller
/// decides the pre-provisioning fallback). Used by `find_newer_exe` so the
/// launcher never execs an unsigned/tampered local binary.
pub fn verify_file_against_sidecar(path: &std::path::Path) -> Result<VerifyOutcome, String> {
    if !embedded_pubkeys().is_provisioned() {
        return Ok(VerifyOutcome::Unprovisioned);
    }
    let sig_path = sidecar_path(path);
    let sig_bytes = std::fs::read(&sig_path)
        .map_err(|_| format!("no signature sidecar: {}", sig_path.display()))?;
    let sig: ManifestSignature =
        serde_json::from_slice(&sig_bytes).map_err(|e| format!("malformed sidecar: {e}"))?;
    let file_bytes = std::fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let msg = sha256_hex(&file_bytes);
    verify_manifest_bytes_with(msg.as_bytes(), &sig, &embedded_pubkeys()).map(|()| VerifyOutcome::Verified)
}

/// The sidecar signature path for a file: `<path>.sig.json`.
fn sidecar_path(path: &std::path::Path) -> std::path::PathBuf {
    let mut s = path.as_os_str().to_os_string();
    s.push(".sig.json");
    std::path::PathBuf::from(s)
}

// ===========================================================================
// Operator-side tooling: keygen + sign (CLI subcommands). These run on the
// operator's machine only; the private keys never touch CI.
// ===========================================================================

/// The encrypted signing-key vault on disk. The two 32-byte seeds (ed25519 +
/// dilithium) are AES-256-GCM-encrypted under an Argon2id key derived from the
/// operator's passphrase. Stored as base64; nothing here is secret WITHOUT the
/// passphrase, but the file must still be kept private + backed up.
#[derive(Debug, Clone, Deserialize, Serialize)]
struct KeyVault {
    /// Format/version marker.
    v: u32,
    /// Argon2id salt (base64).
    salt: String,
    /// AES-256-GCM nonce (base64).
    nonce: String,
    /// AES-256-GCM ciphertext of `ed25519_seed(32) || dilithium_seed(32)` (base64).
    ct: String,
}

fn read_passphrase() -> Result<String, String> {
    // Non-interactive by design (scriptable for `just sign-release`, and avoids
    // TTY-masking complexity). The operator sets the env var transiently for
    // the signing session.
    match std::env::var("HUMANITY_SIGNING_PASSPHRASE") {
        Ok(p) if p.len() >= 12 => Ok(p),
        Ok(_) => Err("HUMANITY_SIGNING_PASSPHRASE is set but too short (need >= 12 chars).".into()),
        Err(_) => Err(
            "Set HUMANITY_SIGNING_PASSPHRASE to your release-signing passphrase first.".into(),
        ),
    }
}

fn derive_vault_key(passphrase: &str, salt: &[u8]) -> Result<[u8; 32], String> {
    use argon2::Argon2;
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|e| format!("argon2 derive failed: {e}"))?;
    Ok(key)
}

fn os_rand(buf: &mut [u8]) -> Result<(), String> {
    getrandom::fill(buf).map_err(|e| format!("OS RNG failed: {e}"))
}

/// `--gen-release-key`: generate a fresh hybrid keypair, write the public keys
/// to `pubkeys_path` (commit this) and the encrypted private seeds to
/// `vault_path` (gitignored; back this up). One-time operator step.
pub fn gen_release_key(pubkeys_path: &str, vault_path: &str) -> Result<(), String> {
    use base64::Engine;
    let passphrase = read_passphrase()?;

    // Generate both keypairs from fresh OS randomness.
    let mut ed_seed = [0u8; 32];
    os_rand(&mut ed_seed)?;
    let ed_sk = ed25519_dalek::SigningKey::from_bytes(&ed_seed);
    let ed_pub = ed_sk.verifying_key();

    let dil = humanity_protocol::pq_crypto::DilithiumKeypair::generate()
        .map_err(|e| format!("dilithium keygen failed: {e}"))?;
    let dil_seed = dil.to_seed();
    let dil_pub = dil.public_key();

    // Encrypt ed_seed || dil_seed under Argon2id(passphrase) + AES-256-GCM.
    let mut salt = [0u8; 16];
    os_rand(&mut salt)?;
    let mut nonce = [0u8; 12];
    os_rand(&mut nonce)?;
    let key = derive_vault_key(&passphrase, &salt)?;
    let mut plaintext = Vec::with_capacity(64);
    plaintext.extend_from_slice(&ed_seed);
    plaintext.extend_from_slice(&dil_seed);
    let ct = {
        use aes_gcm::aead::{Aead, KeyInit};
        use aes_gcm::Aes256Gcm;
        let cipher = Aes256Gcm::new((&key).into());
        cipher
            .encrypt((&nonce).into(), plaintext.as_ref())
            .map_err(|_| "vault encryption failed".to_string())?
    };

    let vault = KeyVault {
        v: 1,
        salt: b64().encode(salt),
        nonce: b64().encode(nonce),
        ct: b64().encode(ct),
    };
    let vault_json =
        serde_json::to_string_pretty(&vault).map_err(|e| format!("serialize vault: {e}"))?;
    std::fs::write(vault_path, vault_json).map_err(|e| format!("write vault {vault_path}: {e}"))?;

    let pubs = SigningPubkeys {
        ed25519: hex::encode(ed_pub.as_bytes()),
        dilithium: hex::encode(&dil_pub),
    };
    let pubs_json =
        serde_json::to_string_pretty(&pubs).map_err(|e| format!("serialize pubkeys: {e}"))?;
    std::fs::write(pubkeys_path, format!("{pubs_json}\n"))
        .map_err(|e| format!("write pubkeys {pubkeys_path}: {e}"))?;

    println!("Release signing key generated.");
    println!("  Public keys  -> {pubkeys_path}  (COMMIT this; it gets compiled in)");
    println!("  Private vault -> {vault_path}  (gitignored; BACK THIS UP, encrypted)");
    println!("  ed25519 pub : {}", pubs.ed25519);
    println!("  dilithium pub: {}...", humanity_core::text::prefix(&pubs.dilithium, 32));
    println!("Next: commit {pubkeys_path}, rebuild, and sign releases with --sign-release.");
    Ok(())
}

/// Load + decrypt the signing seeds from the vault (the passphrase from HUMANITY_SIGNING_PASSPHRASE,
/// the command line's way).
fn load_seeds(vault_path: &str) -> Result<([u8; 32], [u8; 32]), String> {
    load_seeds_with(vault_path, &read_passphrase()?)
}

/// [`load_seeds`] with the passphrase handed in: the app's own form (Settings > Updates, "Hold back a
/// release", 2026-11-28), which asks for it each time and never keeps it.
fn load_seeds_with(vault_path: &str, passphrase: &str) -> Result<([u8; 32], [u8; 32]), String> {
    use base64::Engine;
    let vault_json =
        std::fs::read_to_string(vault_path).map_err(|e| format!("read vault {vault_path}: {e}"))?;
    let vault: KeyVault =
        serde_json::from_str(&vault_json).map_err(|e| format!("parse vault: {e}"))?;
    let salt = b64()
        .decode(vault.salt.as_bytes())
        .map_err(|e| format!("vault salt b64: {e}"))?;
    let nonce = b64()
        .decode(vault.nonce.as_bytes())
        .map_err(|e| format!("vault nonce b64: {e}"))?;
    let ct = b64()
        .decode(vault.ct.as_bytes())
        .map_err(|e| format!("vault ct b64: {e}"))?;
    let key = derive_vault_key(passphrase, &salt)?;
    let plaintext = {
        use aes_gcm::aead::{Aead, KeyInit, Nonce};
        use aes_gcm::Aes256Gcm;
        let cipher = Aes256Gcm::new((&key).into());
        let nonce = Nonce::<Aes256Gcm>::try_from(nonce.as_slice()).map_err(|_| "vault nonce is not 12 bytes".to_string())?;
        cipher
            .decrypt(&nonce, ct.as_ref())
            .map_err(|_| "vault decryption failed (wrong passphrase?)".to_string())?
    };
    if plaintext.len() != 64 {
        return Err("vault plaintext is not 64 bytes".into());
    }
    let mut ed = [0u8; 32];
    let mut dil = [0u8; 32];
    ed.copy_from_slice(&plaintext[..32]);
    dil.copy_from_slice(&plaintext[32..]);
    Ok((ed, dil))
}

/// Sign `manifest_bytes` with BOTH keys; returns the detached signature struct.
pub fn sign_manifest_bytes(
    manifest_bytes: &[u8],
    vault_path: &str,
) -> Result<ManifestSignature, String> {
    sign_with_seeds(manifest_bytes, load_seeds(vault_path)?)
}

/// Sign `bytes` with both seeds.
fn sign_with_seeds(manifest_bytes: &[u8], seeds: ([u8; 32], [u8; 32])) -> Result<ManifestSignature, String> {
    use base64::Engine;
    let (mut ed_seed, mut dil_seed) = seeds;

    let ed_sig = {
        use ed25519_dalek::{Signer, SigningKey};
        let sk = SigningKey::from_bytes(&ed_seed);
        sk.sign(manifest_bytes).to_bytes().to_vec()
    };
    let dil_sig = {
        let kp = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&dil_seed);
        kp.sign(manifest_bytes)
    };
    // The seeds' copies here are wiped once used (key_wrap's volatile wipe).
    humanity_core::platform::key_wrap::wipe(&mut ed_seed);
    humanity_core::platform::key_wrap::wipe(&mut dil_seed);

    Ok(ManifestSignature {
        alg: HYBRID_ALG.to_string(),
        ed25519: b64().encode(ed_sig),
        dilithium: b64().encode(dil_sig),
    })
}

// ── Holding back a bad release (2026-11-28) ──────────────────────────────────
//
// humanity_protocol::release_hold has the statement and its check; src/updater/hold.rs what the apps
// do with it; docs/ai/release.md, "When a bad release ships", the step. These sign it with the
// release key and put it on the release.

/// The vault file the release key lives in, in the source folder (`just gen-release-key` writes it
/// there, gitignored): the release-hold form shows only where it exists (Settings > Updates).
pub fn release_key_here() -> Option<std::path::PathBuf> {
    let path = release_key_path();
    path.is_file().then_some(path)
}

/// Where [`release_key_here`] looks: the source folder's `release-signing-key.enc`, or, in a test
/// that asked for it, the test's own path (`set_release_key_path_here`).
fn release_key_path() -> std::path::PathBuf {
    #[cfg(test)]
    if let Some(path) = KEY_PATH_HERE.with(|k| k.borrow().clone()) {
        return path;
    }
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("release-signing-key.enc")
}

#[cfg(test)]
thread_local! {
    /// ONE TEST THREAD's answer to "is the release key here" (2026-11-29): the path looked at instead
    /// of the source folder's, so a test of a page that shows the release-hold form gets the same
    /// answer on every machine. Before it, the phone sweep (gui/phone_path_tests.rs) drew the form,
    /// and counted its faults, only on the computer whose checkout holds the real key: 9 faults on
    /// Settings > Updates there against a budget of 2 written where the file is absent. A test points
    /// it at a path of its own, a stand-in file it made (nothing secret is read or copied) or one
    /// that does not exist; the same `is_file` check as in the app then decides.
    static KEY_PATH_HERE: std::cell::RefCell<Option<std::path::PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// Look for the release key at `path` on THIS THREAD, or back at the source folder with `None`
/// (tests only; see `KEY_PATH_HERE`).
#[cfg(test)]
pub(crate) fn set_release_key_path_here(path: Option<std::path::PathBuf>) {
    KEY_PATH_HERE.with(|k| *k.borrow_mut() = path);
}

/// A statement holding back (or, `held` false, lifting the hold on) `version`, with `reason`, signed
/// with the release key in `vault` unlocked by `passphrase`: (the statement's bytes, its signature
/// file's bytes). It is checked against the release keys compiled into this build before it is
/// handed back, so a key that is not the project's is caught here, not by every app.
pub fn sign_release_hold(version: &str, held: bool, reason: &str, passphrase: &str, vault: &std::path::Path) -> Result<(Vec<u8>, Vec<u8>), String> {
    sign_release_hold_checked(version, held, reason, passphrase, vault, &embedded_pubkeys())
}

/// [`sign_release_hold`], checked against `keys` (a test's own; the compiled-in ones otherwise).
fn sign_release_hold_checked(version: &str, held: bool, reason: &str, passphrase: &str, vault: &std::path::Path, keys: &SigningPubkeys) -> Result<(Vec<u8>, Vec<u8>), String> {
    use humanity_protocol::release_hold::{check_release_hold_with, plain_reason, ReleaseHold};
    let version = version.trim().trim_start_matches('v');
    if !humanity_protocol::release_signature::is_plain_version(version) {
        return Err(format!("{version:?} is not a version (digits and dots, such as 0.1575.0)"));
    }
    if !plain_reason(reason) {
        return Err(format!("the reason must be one line of at most {} characters", humanity_protocol::release_hold::REASON_MAX_CHARS));
    }
    let issued_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let hold = ReleaseHold::new(version, held, reason, issued_at);
    let bytes = serde_json::to_vec_pretty(&hold).map_err(|e| format!("serialize the hold: {e}"))?;
    let seeds = load_seeds_with(&vault.to_string_lossy(), passphrase)?;
    let sig = serde_json::to_vec_pretty(&sign_with_seeds(&bytes, seeds)?).map_err(|e| format!("serialize the signature: {e}"))?;
    check_release_hold_with(&bytes, &sig, keys).map_err(|e| format!("the signed hold does not check out against this build's release keys: {e}"))?;
    Ok((bytes, sig))
}

/// Hold back (or lift the hold on) the published release `version`: [`sign_release_hold`], the two
/// files written to a fresh folder, then uploaded to the release with the GitHub command-line tool
/// (`gh release upload --clobber`, so a newer statement replaces an older one). What was done, in words,
/// or why not. The form in Settings > Updates calls it, and `just hold-release` does the same by hand.
pub fn hold_release(version: &str, held: bool, reason: &str, passphrase: &str, vault: &std::path::Path) -> Result<String, String> {
    use humanity_protocol::release_hold::{HOLD_NAME, HOLD_SIG_NAME};
    let (bytes, sig) = sign_release_hold(version, held, reason, passphrase, vault)?;
    let tag = format!("v{}", version.trim().trim_start_matches('v'));
    let dir = std::env::temp_dir().join(format!("hos-release-hold-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let (hold_path, sig_path) = (dir.join(HOLD_NAME), dir.join(HOLD_SIG_NAME));
    std::fs::write(&hold_path, &bytes).map_err(|e| format!("{}: {e}", hold_path.display()))?;
    std::fs::write(&sig_path, &sig).map_err(|e| format!("{}: {e}", sig_path.display()))?;
    let mut cmd = std::process::Command::new("gh");
    cmd.args(["release", "upload", &tag, "--repo", "Shaostoul/Humanity", "--clobber"]).arg(&hold_path).arg(&sig_path);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no console flashes up
    }
    let out = cmd.output();
    let _ = std::fs::remove_dir_all(&dir);
    let out = out.map_err(|e| format!("the GitHub command-line tool (gh) could not be started: {e}"))?;
    if !out.status.success() {
        return Err(format!("gh release upload {tag}: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(if held { format!("{tag} is held back; apps see it within the hour, and before any download or install of it") } else { format!("the hold on {tag} is lifted") })
}

/// `--hold-release <version> [--lift] [--reason <words>] [vault]`: write `release-hold.json` and its
/// signature into the working folder (the passphrase from HUMANITY_SIGNING_PASSPHRASE), for `just
/// hold-release` to upload.
pub fn hold_release_files(version: &str, held: bool, reason: &str, vault: &str) -> Result<(), String> {
    use humanity_protocol::release_hold::{HOLD_NAME, HOLD_SIG_NAME};
    let mut passphrase = read_passphrase()?;
    let signed = sign_release_hold(version, held, reason, &passphrase, std::path::Path::new(vault));
    humanity_core::platform::key_wrap::wipe_string(&mut passphrase);
    let (bytes, sig) = signed?;
    std::fs::write(HOLD_NAME, &bytes).map_err(|e| format!("write {HOLD_NAME}: {e}"))?;
    std::fs::write(HOLD_SIG_NAME, &sig).map_err(|e| format!("write {HOLD_SIG_NAME}: {e}"))?;
    println!("Signed and self-checked -> {HOLD_NAME}, {HOLD_SIG_NAME} ({} v{})", if held { "holding back" } else { "lifting the hold on" }, version.trim_start_matches('v'));
    Ok(())
}

/// `--sign-release <manifest.json>`: read the manifest bytes verbatim, sign
/// them, and write `<manifest>.sig.json` next to it. Also re-verifies its own
/// output against the embedded pubkeys as a sanity check before exiting.
pub fn sign_release(manifest_path: &str, vault_path: &str) -> Result<(), String> {
    let manifest_bytes =
        std::fs::read(manifest_path).map_err(|e| format!("read manifest {manifest_path}: {e}"))?;
    // Fail early if the manifest isn't even valid JSON of the right shape.
    let _parsed: ReleaseManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|e| format!("manifest is not a valid ReleaseManifest: {e}"))?;

    let sig = sign_manifest_bytes(&manifest_bytes, vault_path)?;
    let sig_json = serde_json::to_string_pretty(&sig).map_err(|e| format!("serialize sig: {e}"))?;
    let sig_path = format!("{manifest_path}.sig.json");
    std::fs::write(&sig_path, format!("{sig_json}\n"))
        .map_err(|e| format!("write sig {sig_path}: {e}"))?;

    // Self-check: the signature we just wrote must verify against the embedded
    // pubkeys (catches a key/file mismatch before the operator ships it).
    match verify_manifest_bytes(&manifest_bytes, &sig)? {
        VerifyOutcome::Verified => {
            println!("Signed + self-verified OK -> {sig_path}");
        }
        VerifyOutcome::Unprovisioned => {
            println!(
                "Signed -> {sig_path}\nWARNING: the embedded pubkeys are empty, so this build can't \
                 self-verify. Commit data/release/signing_pubkeys.json and rebuild, then re-run to \
                 confirm."
            );
        }
    }
    Ok(())
}

/// `--sign-file <path>`: sign a standalone binary (e.g. an archived
/// `vX_HumanityOS.exe`) so the local launcher will trust it. Writes
/// `<path>.sig.json` (hybrid signature over the file's SHA-256). Used by
/// `just build-game` to sign each archived dev build when the operator's
/// passphrase is available.
pub fn sign_file(path: &str, vault_path: &str) -> Result<(), String> {
    let p = std::path::Path::new(path);
    let file_bytes = std::fs::read(p).map_err(|e| format!("read {path}: {e}"))?;
    let msg = sha256_hex(&file_bytes);
    let sig = sign_manifest_bytes(msg.as_bytes(), vault_path)?;
    let sig_json = serde_json::to_string_pretty(&sig).map_err(|e| format!("serialize sig: {e}"))?;
    let sig_path = sidecar_path(p);
    std::fs::write(&sig_path, format!("{sig_json}\n"))
        .map_err(|e| format!("write {}: {e}", sig_path.display()))?;
    println!("Signed file -> {}", sig_path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    // The verification's own tests (both signatures, a tampered manifest, another key, the updater's
    // whole artifact check, and the real signed releases against the compiled-in keys) moved with it
    // to crates/humanity-protocol/src/release_signature_tests.rs on 2026-11-02.
    use super::*;

    /// A rig boot must run the exe it checked: the env var or a portable
    /// marker keeps find_newer_exe from handing the launch to another build
    /// (BUG-133). Red first (2026-10-03, with the fn returning None): it
    /// panicked with "the env var must block the hand-off".
    #[test]
    fn handoff_is_blocked_by_the_env_var_or_a_portable_marker() {
        assert_eq!(handoff_block_reason(None, false), None, "a plain launch may hand off");
        assert_eq!(handoff_block_reason(Some(""), false), None, "an empty value is unset");
        assert_eq!(handoff_block_reason(Some("0"), false), None, "\"0\" is off");
        assert!(handoff_block_reason(Some("1"), false).is_some(), "the env var must block the hand-off");
        assert!(handoff_block_reason(Some("yes"), false).is_some(), "any other value blocks it too");
        assert!(handoff_block_reason(None, true).is_some(), "a portable instance never hands off");
        assert!(handoff_block_reason(Some("0"), true).is_some(), "\"0\" does not override the marker");
    }

    /// A vault holding fixed seeds, locked by `passphrase`, the format `--gen-release-key` writes, and
    /// the public keys those seeds make.
    fn test_vault(dir: &std::path::Path, passphrase: &str) -> (std::path::PathBuf, SigningPubkeys) {
        use aes_gcm::aead::{Aead, KeyInit};
        use aes_gcm::Aes256Gcm;
        use base64::Engine;
        let (ed_seed, dil_seed) = ([3u8; 32], [5u8; 32]);
        let (salt, nonce) = ([1u8; 16], [2u8; 12]);
        let key = derive_vault_key(passphrase, &salt).unwrap();
        let ct = Aes256Gcm::new((&key).into()).encrypt((&nonce).into(), [ed_seed, dil_seed].concat().as_ref()).unwrap();
        let vault = KeyVault { v: 1, salt: b64().encode(salt), nonce: b64().encode(nonce), ct: b64().encode(ct) };
        let path = dir.join("release-signing-key.enc");
        std::fs::write(&path, serde_json::to_string(&vault).unwrap()).unwrap();
        let ed_pub = ed25519_dalek::SigningKey::from_bytes(&ed_seed).verifying_key();
        let dil_pub = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&dil_seed).public_key();
        (path, SigningPubkeys { ed25519: hex::encode(ed_pub.as_bytes()), dilithium: hex::encode(dil_pub) })
    }

    /// HOLDING A RELEASE BACK SIGNS WITH THE RELEASE KEY, UNLOCKED BY THE PASSPHRASE TYPED (2026-11-28,
    /// Settings > Updates and `--hold-release`): the statement made checks out against the key's public
    /// half and says what was asked; a wrong passphrase signs nothing; a reason the update line could
    /// not show as it is, or a version that is not one, is refused before the key is touched.
    ///
    /// Seen red 2026-11-29 with sign_release_hold_checked skipping its check of the signed statement
    /// and signing with seeds of zeros instead of the vault's: "it checks out: \"ed25519 signature
    /// verification FAILED\"".
    #[test]
    fn holding_a_release_back_signs_with_the_release_key() {
        let dir = humanity_core::test_temp::dir("release_hold_sign");
        let (vault, pubs) = test_vault(dir.path(), "a long enough passphrase");
        let (bytes, sig) = sign_release_hold_checked("v0.1575.0", true, "The chat page closes on start.", "a long enough passphrase", &vault, &pubs)
            .unwrap_or_else(|e| panic!("the statement does not check out against the key it was signed with: {e}"));
        let hold = humanity_protocol::release_hold::check_release_hold_with(&bytes, &sig, &pubs).expect("it checks out");
        assert!(hold.held && hold.version == "0.1575.0" && hold.reason == "The chat page closes on start." && hold.issued_at > 1_700_000_000);
        let lifted = sign_release_hold_checked("0.1575.0", false, "", "a long enough passphrase", &vault, &pubs).expect("a lift");
        assert!(!humanity_protocol::release_hold::check_release_hold_with(&lifted.0, &lifted.1, &pubs).unwrap().held);
        let wrong = sign_release_hold_checked("v0.1575.0", true, "", "not the passphrase at all", &vault, &pubs);
        assert!(matches!(&wrong, Err(e) if e.contains("wrong passphrase")), "a wrong passphrase signed: {wrong:?}");
        assert!(sign_release_hold_checked("v0.1575.0", true, "two\nlines", "a long enough passphrase", &vault, &pubs).is_err());
        assert!(sign_release_hold_checked("latest", true, "", "a long enough passphrase", &vault, &pubs).is_err());
    }

    /// THE SIGNER'S ED25519 HALF IS A KNOWN ANSWER (2026-11-29, RUSTSEC-2026-0620: ed25519-dalek
    /// 2.2.0 to 3.0.0, curve25519-dalek 4.1.3 to 5.1.0). Ed25519 is deterministic (RFC 8032), so the
    /// signer `--sign-release` runs gives exactly these bytes for the seed [7;32] over the verbatim
    /// v0.1547.0 manifest, whatever the library version: computed independently with Node's crypto
    /// (OpenSSL), pinned on 2.2.0 and held through the upgrade. The protocol crate's
    /// `ed25519_bytes_are_rfc8032_known_answers_and_survive_the_library_upgrade` pins the same
    /// value and passes it through the release check; here the check takes the signer's whole pair.
    ///
    /// Seen green on 2.2.0 and on 3.0.0. Seen red on 3.0.0 with the pinned value's last byte changed
    /// (05 to 06): "the release signer's Ed25519 bytes changed", and again alone.
    #[test]
    fn the_release_signers_ed25519_half_is_a_known_answer() {
        use base64::Engine;
        let manifest = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/release/v0.1547.0/release-manifest.json"))
            .expect("the manifest fixture");
        let sig = sign_with_seeds(&manifest, ([7u8; 32], [9u8; 32])).expect("signs");
        assert_eq!(
            hex::encode(b64().decode(sig.ed25519.as_bytes()).unwrap()),
            "1673a3215c958fd6957d80a84ec7016f7ec3509057fe78d24e7db19d0b3f3665d74c92ef2439a09e7986c8e0569aefb625a95a98a53bd7e54d185740a4385b05",
            "the release signer's Ed25519 bytes changed: Ed25519 is deterministic, so the library's output drifted"
        );
        let pubs = SigningPubkeys {
            ed25519: "ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c".to_string(),
            dilithium: hex::encode(humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&[9u8; 32]).public_key()),
        };
        assert!(verify_manifest_bytes_with(&manifest, &sig, &pubs).is_ok(), "the signer's pair does not pass the release check");
    }

    /// THE RELEASE KEY'S VAULT AND THE SIGNER'S DILITHIUM3 HALF ARE KNOWN ANSWERS (2026-12-06, before
    /// aes-gcm 0.10 moved to 0.11 and ml-dsa 0.1.1 to 0.1.2). The vault `--gen-release-key` writes
    /// (Argon2id with the argon2 crate's default parameters, m 19,456 KiB, t 2, p 1, then
    /// AES-256-GCM) for fixed seeds, salt and nonce is exactly the ciphertext Node's crypto makes
    /// (OpenSSL's Argon2id and AES-256-GCM), and a vault frozen as that ciphertext opens to its seeds:
    /// a changed byte would lock the operator out of the release key. The Dilithium3 / ML-DSA-65 half
    /// the signer makes from the seed [9;32] over the verbatim v0.1547.0 manifest is FIPS 204's
    /// deterministic signature, the same bytes the vendored noble bundle makes with `extraEntropy:
    /// false`: its length, first 32 bytes and BLAKE3 are pinned from noble.
    ///
    /// Seen green on aes-gcm 0.10.3 and ml-dsa 0.1.1 before the upgrade.
    #[test]
    fn the_release_key_vault_and_the_dilithium_half_are_known_answers() {
        use base64::Engine;
        const VAULT_CT: &str = "OazNGzdYdhkJcjhryCtlC0lazeiOx6BoaQ4zH/tSRRVcxun7J6YpvkfedeCiayb4Z71sZeGp1s9NvOt3As5EkHuzVqOsXI4i+Ki3c1+q1w0=";
        let dir = humanity_core::test_temp::dir("release_vault_kat");
        let (written, _) = test_vault(dir.path(), "a long enough passphrase");
        let vault: KeyVault = serde_json::from_str(&std::fs::read_to_string(&written).unwrap()).unwrap();
        assert_eq!(vault.ct, VAULT_CT, "the release key's vault is not the bytes OpenSSL makes");
        assert_eq!(hex::encode(derive_vault_key("a long enough passphrase", &[1u8; 16]).unwrap()), "71bce5df9118381892f218372547ac6695e17580ae00d72695195ae2381ea80c", "Argon2id");

        let frozen = dir.path().join("frozen-release-signing-key.enc");
        let json = serde_json::json!({ "v": 1, "salt": b64().encode([1u8; 16]), "nonce": b64().encode([2u8; 12]), "ct": VAULT_CT });
        std::fs::write(&frozen, json.to_string()).unwrap();
        assert_eq!(load_seeds_with(frozen.to_str().unwrap(), "a long enough passphrase"), Ok(([3u8; 32], [5u8; 32])), "the frozen vault opens to its seeds");
        assert!(load_seeds_with(frozen.to_str().unwrap(), "not the passphrase at all").is_err(), "a wrong passphrase");

        let manifest = std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/release/v0.1547.0/release-manifest.json"))
            .expect("the manifest fixture");
        let dil = b64().decode(sign_with_seeds(&manifest, ([7u8; 32], [9u8; 32])).expect("signs").dilithium.as_bytes()).unwrap();
        assert_eq!(dil.len(), 3309, "an ML-DSA-65 signature");
        assert_eq!(hex::encode(&dil[..32]), "4604808a9b479b38c7e7f214bf3ead66e70036b8a086f2f569ef7c4bdf0c319d", "the Dilithium3 half's first bytes");
        assert_eq!(blake3::hash(&dil).to_hex().as_str(), "d34313c0a07c7ec99c11a800d3e752dbabd4739aa08529394ed0dfd6b7fba6e5", "the Dilithium3 half drifted from noble's deterministic signature");
    }

    #[test]
    fn sidecar_path_appends_suffix() {
        let p = std::path::Path::new("/tmp/v0.418.0_HumanityOS.exe");
        assert_eq!(
            sidecar_path(p),
            std::path::PathBuf::from("/tmp/v0.418.0_HumanityOS.exe.sig.json")
        );
    }
}
