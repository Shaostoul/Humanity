//! ONE CBOR DECODER lint (BUG-517, 2026-12-13).
//!
//! The desktop, the relay and the website read the same signed and stored bytes, and they used to
//! read them through more than one decoder: ciborium called directly (the Market's validators and
//! the desktop's directory), a plain `from_canonical_bytes` that read a repeated key, unsorted keys,
//! a float or bytes left over, and a strict one beside it for organisations alone. Each app could
//! then give a different answer for the same signed bytes. Now each app has ONE decoder, and it
//! refuses anything that is not exactly the canonical encoding of what it holds:
//!
//! - Rust (the desktop and the relay): `humanity_protocol::encoding::from_canonical_bytes`, in
//!   crates/humanity-protocol/src/encoding.rs, the one place ciborium reads bytes;
//! - the website: `decodeCanonicalCbor` in web/shared/canonical-cbor.js, its only decoder.
//!
//! This lint fails on `ciborium::from_reader` (or `ciborium::de::from_reader`) anywhere under src/,
//! crates/*/src/ and tests/ but the home file, and on the old strict names in either language. The
//! scanner runs on a synthetic source first (a positive control), and the home files must be found
//! and hold the one call each, so a walk that stopped seeing a folder cannot pass.
//!
//! Std-only, compiled standalone like the other lints (no native bin link):
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/cbor_decoder_lint.rs
//!
//! Red first, 2026-12-13, against the tree at feb0a73f5: 18 findings. ciborium read directly by the
//! Market's two validators (market_payloads.rs) and the desktop directory's two decodes
//! (market_directory.rs) and by four tests inspecting payloads; the strict name beside the plain
//! decoder in encoding.rs (4) and org.rs (2); and on the website a second decoder exported from
//! canonical-cbor.js, named there and twice in org-log.js.

use std::fs;
use std::path::{Path, PathBuf};

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The one file whose code may call ciborium's reader.
const RUST_HOME: &str = "crates/humanity-protocol/src/encoding.rs";
/// The website's one decoder.
const WEB_HOME: &str = "web/shared/canonical-cbor.js";

/// A Rust decode of CBOR that is not the one decoder.
const RUST_FORBIDDEN: &[&str] = &["ciborium::from_reader", "ciborium::de::from_reader", "from_canonical_bytes_strict"];
/// The website's old second decoder.
const WEB_FORBIDDEN: &[&str] = &["decodeCanonicalCborStrict"];

/// Every file with extension `ext` under `dir`, walked.
fn walk(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            // The vendored bundles are other people's code; nothing of ours is in them.
            if p.file_name().map_or(false, |n| n == "vendor") {
                continue;
            }
            walk(&p, ext, out);
        } else if p.extension().map_or(false, |x| x == ext) {
            out.push(p);
        }
    }
}

/// Every `.rs` file under src/, crates/<name>/src/ and tests/.
fn rust_sources() -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk(&repo().join("src"), "rs", &mut out);
    walk(&repo().join("tests"), "rs", &mut out);
    if let Ok(rd) = fs::read_dir(repo().join("crates")) {
        for e in rd.flatten() {
            if e.path().is_dir() {
                walk(&e.path().join("src"), "rs", &mut out);
            }
        }
    }
    out.sort();
    out
}

/// Every `.js` file under web/ (the website's own code; app/web/ is a copy made from it).
fn web_sources() -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk(&repo().join("web"), "js", &mut out);
    out.sort();
    out
}

fn rel(p: &Path) -> String {
    p.strip_prefix(repo()).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

/// Each line of `src` with its line comment cut off (from `//` on) and a block comment's lines that
/// begin with `*` dropped: a comment may name what it likes.
fn code_lines(src: &str) -> Vec<(usize, String)> {
    src.lines()
        .enumerate()
        .filter_map(|(i, l)| {
            let t = l.trim_start();
            if t.starts_with('*') || t.starts_with("/*") {
                return None;
            }
            let code = match l.find("//") {
                Some(at) => &l[..at],
                None => l,
            };
            Some((i + 1, code.to_string()))
        })
        .collect()
}

/// `(line, spelling)` for each forbidden spelling in `src`'s code.
fn findings(src: &str, forbidden: &[&str]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (n, line) in code_lines(src) {
        for f in forbidden {
            if line.contains(f) {
                out.push((n, f.to_string()));
            }
        }
    }
    out
}

#[test]
fn the_scanner_finds_what_it_looks_for() {
    let synthetic = "fn a() {\n    let v: Value = ciborium::from_reader(bytes).unwrap();\n    // ciborium::from_reader in a comment is fine\n    let w = encoding::from_canonical_bytes_strict(b);\n}\n";
    assert_eq!(findings(synthetic, RUST_FORBIDDEN), vec![(2, "ciborium::from_reader".to_string()), (4, "from_canonical_bytes_strict".to_string())]);
    let js = "import { decodeCanonicalCborStrict } from './canonical-cbor.js';\n// decodeCanonicalCborStrict was here\n";
    assert_eq!(findings(js, WEB_FORBIDDEN), vec![(1, "decodeCanonicalCborStrict".to_string())]);
}

#[test]
fn every_app_reads_cbor_through_its_one_decoder() {
    let rust = rust_sources();
    let web = web_sources();
    let rust_names: Vec<String> = rust.iter().map(|p| rel(p)).collect();
    let web_names: Vec<String> = web.iter().map(|p| rel(p)).collect();
    assert!(rust_names.iter().any(|n| n == RUST_HOME), "the walk did not find {RUST_HOME}: the lint would see nothing");
    assert!(web_names.iter().any(|n| n == WEB_HOME), "the walk did not find {WEB_HOME}: the lint would see nothing");
    let me = "tests/cbor_decoder_lint.rs";
    let mut bad = Vec::new();
    // The homes hold their one decoder, so the scanner sees it where it is allowed.
    let home = fs::read_to_string(repo().join(RUST_HOME)).unwrap();
    let home_code = home.split("#[cfg(test)]").next().unwrap();
    let calls = home_code.matches("ciborium::from_reader(").count();
    if calls != 1 {
        bad.push(format!("{RUST_HOME}: ciborium reads bytes in {calls} places; exactly one, from_canonical_bytes"));
    }
    let decoders = fs::read_to_string(repo().join(WEB_HOME)).unwrap().matches("export function decode").count();
    if decoders != 1 {
        bad.push(format!("{WEB_HOME}: {decoders} decoders exported; exactly one, decodeCanonicalCbor"));
    }
    for (path, name) in rust.iter().zip(&rust_names) {
        if name == me {
            continue;
        }
        let Ok(src) = fs::read_to_string(path) else { continue };
        for (n, f) in findings(&src, RUST_FORBIDDEN) {
            if name == RUST_HOME && f != "from_canonical_bytes_strict" {
                continue;
            }
            bad.push(format!("{name}:{n}: `{f}` decodes CBOR beside the one decoder: use humanity_protocol::encoding::from_canonical_bytes"));
        }
    }
    for (path, name) in web.iter().zip(&web_names) {
        let Ok(src) = fs::read_to_string(path) else { continue };
        for (n, f) in findings(&src, WEB_FORBIDDEN) {
            bad.push(format!("{name}:{n}: `{f}` is gone: the website's one decoder is decodeCanonicalCbor"));
        }
    }
    assert!(bad.is_empty(), "{} CBOR read(s) beside the one decoder:\n  {}", bad.len(), bad.join("\n  "));
}
