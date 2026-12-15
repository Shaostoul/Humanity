//! The identity's secret stays inside the key holder (2026-12-14; src/net/keys.rs,
//! docs/design/base-service.md, section 8, "Preparing the code", prep A, seam 1).
//!
//! WHY: the base-service split runs the game as a second program that never holds the key; it asks
//! the base service for signatures over a pipe, and the base service's signing policy decides by
//! what each one is for. That works only if every use of the key already goes through one door,
//! `IdentityKeys`, which signs, opens and derives by name and never hands out its 32 bytes. Before
//! this seam the bytes sat in `GuiState::private_key_bytes`, read and copied by about 60 files.
//!
//! WHAT THIS HOLDS (outside test code; the server's src/relay/ is a different program and keeps its
//! own keys):
//! 1. `private_key_bytes` is gone and stays gone, everywhere in src/.
//! 2. The primitives that take the raw secret (src/net/identity.rs's signers and derivations,
//!    `derive_dilithium_seed`, `derive_kyber_seed`, `DmPqKeypair::from_bip39_seed`) are called only
//!    by the holder itself, their own homes, and the code that recovers a key from recovery shares
//!    (before any holder exists). Anything else asks the holder: `keys.sign_request(...)`,
//!    `keys.dm_keypair()`, `keys.file_key(...)`.
//! 3. `IdentityKeys::secret()` is called only by the code that stores the key (sealing it under the
//!    passphrase or a PIN, the key store) and the recovery shares.
//! 4. `lend_secret(` (the protocol crate's builders that still take the bytes) is counted, and the
//!    count only goes down: the rung that hands those builders a signer retires it.
//!
//! Seen red 2026-12-14: on the real tree it caught src/gui/pages/title.rs deriving the identity from
//! the restored bytes itself (now it builds the holder first), which a first draft missed because
//! it stopped reading a file at its first inline test module; then on a planted tree, one problem
//! per check: `s.private_key_bytes`, `k.secret()` in a page, `derive_dilithium_seed(` after a test
//! module (one inside it was rightly skipped), and one `lend_secret(` over a budget of 0.
//!
//! Std-only, compiled standalone like the other lints:
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/key_holder_lint.rs

use std::fs;
use std::path::{Path, PathBuf};

/// Callers of `lend_secret(` outside test code. Only goes down.
const LENDS: usize = 13;

/// Functions that take the identity's raw secret.
const PRIMITIVES: &[&str] = &[
    "pq_sign_chat",
    "pq_sign_request",
    "pq_object_keypair",
    "pq_sign_raw",
    "derive_pq_identity",
    "from_bip39_seed",
    "derive_dilithium_seed",
    "derive_kyber_seed",
    "wallet_signing_key",
    "wallet_secret_from_seed",
    "wallet_pubkey_hex",
    "wallet_address",
    "mnemonic_from_seed",
    "device_link_url",
    "device_link_url_for",
    "device_link_payload_json",
    "identify_response",
];

/// Where the primitives may be called: the holder, their own homes, the release keys (the
/// project's, not a person's), and the recovery of a key from recovery shares.
const PRIMITIVE_HOMES: &[&str] = &[
    "src/net/keys.rs",
    "src/net/identity.rs",
    "src/net/dm_pq.rs",
    "src/release_update.rs",
    "src/gui/pages/settings/recovery.rs",
    "src/gui/pages/settings/recovery_net.rs",
];

/// Where `.secret()` may be called: the holder and the code that stores the key.
const SECRET_READERS: &[&str] = &[
    "src/net/keys.rs",
    "src/gui/widgets/passphrase_modal.rs",
    "src/gui/pages/settings.rs",
    "src/gui/pages/settings/recovery.rs",
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn is_test_file(rel: &str) -> bool {
    rel.ends_with("_tests.rs") || rel.ends_with("/tests.rs") || rel.contains("/tests/") || rel.contains("crossing_tests") || rel.ends_with("ui_snapshots.rs")
}

/// The file's code without its inline test modules, line comments dropped. A test module is
/// `#[cfg(test)]` then `mod name {`, skipped to its closing brace (title.rs has code after one);
/// `#[cfg(test)] mod x_tests;` only names a test file, which `is_test_file` skips on its own.
fn code_of(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(|l| match l.find("//") { Some(at) if !l[..at].contains('"') => &l[..at], _ => l }).collect();
    let mut kept = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        if lines[i].trim() == "#[cfg(test)]" {
            let mut j = i + 1;
            while j < lines.len() && lines[j].trim().is_empty() {
                j += 1;
            }
            let next = lines.get(j).map(|l| l.trim()).unwrap_or("");
            let is_mod = next.starts_with("mod ") || next.starts_with("pub mod ") || next.starts_with("pub(crate) mod ");
            if is_mod && next.ends_with('{') {
                let mut depth = 0i64;
                while j < lines.len() {
                    depth += lines[j].matches('{').count() as i64 - lines[j].matches('}').count() as i64;
                    j += 1;
                    if depth <= 0 {
                        break;
                    }
                }
                i = j;
                continue;
            }
        }
        kept.push(lines[i]);
        i += 1;
    }
    kept.join("\n")
}

/// Calls of `name(` as a free function or a path (`x::name(`), never a method (`.name(`) or the
/// definition (`fn name(`).
fn free_calls(code: &str, name: &str) -> usize {
    let needle = format!("{name}(");
    let mut n = 0;
    let mut from = 0;
    while let Some(at) = code[from..].find(&needle) {
        let i = from + at;
        let before = code[..i].chars().next_back();
        let is_ident = before.is_some_and(|c| c.is_alphanumeric() || c == '_');
        let is_method = before == Some('.');
        let is_def = code[..i].ends_with("fn ");
        if !is_ident && !is_method && !is_def {
            n += 1;
        }
        from = i + needle.len();
    }
    n
}

#[test]
fn the_secret_stays_inside_the_key_holder() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    files.sort();
    let mut wrong = Vec::new();
    let mut lends = Vec::new();
    let mut lend_total = 0;
    for f in &files {
        let rel = f.strip_prefix(root).unwrap_or(f).to_string_lossy().replace('\\', "/");
        if rel.starts_with("src/relay/") {
            continue;
        }
        let Ok(text) = fs::read_to_string(f) else { continue };
        if text.lines().any(|l| l.split("//").next().unwrap_or("").contains("private_key_bytes")) {
            wrong.push(format!("{rel}: private_key_bytes is gone; the unlocked identity is GuiState.identity.identity_keys"));
        }
        if is_test_file(&rel) {
            continue;
        }
        let code = code_of(&text);
        if !PRIMITIVE_HOMES.iter().any(|h| rel.starts_with(h)) {
            for p in PRIMITIVES {
                if free_calls(&code, p) > 0 {
                    wrong.push(format!("{rel}: {p}( takes the raw secret; ask the key holder (src/net/keys.rs) by name"));
                }
            }
        }
        if !SECRET_READERS.iter().any(|h| rel.starts_with(h)) && code.contains(".secret()") {
            wrong.push(format!("{rel}: .secret() is only for the code that stores the key; ask the key holder by name"));
        }
        if rel != "src/net/keys.rs" {
            let n = code.matches("lend_secret(").count();
            if n > 0 {
                lends.push(format!("{rel}: {n}"));
                lend_total += n;
            }
        }
    }
    assert!(wrong.is_empty(), "the identity's secret leaves the key holder:\n  {}", wrong.join("\n  "));
    assert!(
        lend_total <= LENDS,
        "lend_secret( is called {} more times than the {LENDS} allowed. Give the protocol builder a signer \
         (IdentityKeys::with_signing_key) instead of the bytes:\n  {}",
        lend_total - LENDS,
        lends.join("\n  ")
    );
    assert!(lend_total >= LENDS, "lend_secret( is called {lend_total} times, under the {LENDS} allowed: lower LENDS in tests/key_holder_lint.rs to {lend_total}");
}
