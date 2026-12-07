//! HTTP CLIENT lint (2026-12-06, the dependency pass that moved reqwest to 0.13 and ureq to 3).
//!
//! Both HTTP clients are built without a TLS provider of their own (`rustls-no-provider`): left to
//! themselves, reqwest 0.13 and ureq 3 each choose their own provider and certificate roots
//! (reqwest's the operating system's certificate checker, which a phone's APK cannot run). So each
//! client is begun ONE way, from the one file that names rustls's one provider (aws-lc-rs since
//! 2026-12-06, the hybrid post-quantum key exchange X25519MLKEM768 first; ring before) and the
//! compiled-in Mozilla roots:
//!
//! - reqwest (the server, and the tests that talk to it): `humanity_protocol::http_client::client()`
//!   or `client_builder()`, in crates/humanity-protocol/src/http_client.rs. A client from
//!   `reqwest::Client::new()`, `reqwest::Client::builder()` or `reqwest::get` has no provider and
//!   PANICS when it is built.
//! - ureq (the desktop app): `crate::net::http::{get, post, put, head}` or an agent from
//!   `crate::net::http::config()`, in src/net/http.rs. A request on ureq's own default agent
//!   (`ureq::get`) or an agent from `ureq::Agent::config_builder()` has no provider and FAILS on its
//!   first https address, at run time, where no test may be looking.
//!
//! This lint fails on any of those spellings outside the two files, in code under src/,
//! crates/*/src/ and tests/ (a comment that mentions them is fine). The scanner is run on a
//! synthetic source first (a positive control), and the two files themselves must be found by the
//! walk and must hold the calls they wrap, so a walk that stopped seeing a folder cannot pass.
//!
//! Std-only, compiled standalone like the other lints (no native bin link):
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/http_client_lint.rs

use std::fs;
use std::path::{Path, PathBuf};

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The one file that may build a reqwest client.
const REQWEST_HOME: &str = "crates/humanity-protocol/src/http_client.rs";
/// The one file that may begin a ureq request on ureq's own terms.
const UREQ_HOME: &str = "src/net/http.rs";

/// The spellings that build a reqwest client without this project's TLS.
const REQWEST_FORBIDDEN: &[&str] = &["reqwest::Client::new(", "reqwest::Client::builder(", "reqwest::ClientBuilder::new(", "reqwest::get(", "reqwest::blocking"];
/// The spellings that begin a ureq request or agent without this project's TLS.
const UREQ_FORBIDDEN: &[&str] = &[
    "ureq::get(",
    "ureq::post(",
    "ureq::put(",
    "ureq::head(",
    "ureq::delete(",
    "ureq::patch(",
    "ureq::options(",
    "ureq::trace(",
    "ureq::connect(",
    "ureq::run(",
    "ureq::Agent::config_builder(",
    "ureq::Agent::new_with_defaults(",
    "ureq::Agent::new_with_config(",
    "ureq::Agent::default(",
    "ureq::config::Config::builder(",
    "ureq::AgentBuilder",
];

/// Every `.rs` file under src/, crates/<name>/src/ and tests/.
fn rust_sources() -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().map_or(false, |x| x == "rs") {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(&repo().join("src"), &mut out);
    walk(&repo().join("tests"), &mut out);
    if let Ok(rd) = fs::read_dir(repo().join("crates")) {
        for e in rd.flatten() {
            if e.path().is_dir() {
                walk(&e.path().join("src"), &mut out);
            }
        }
    }
    out.sort();
    out
}

fn rel(p: &Path) -> String {
    p.strip_prefix(repo()).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

/// Each line of `src` with its line comment cut off (from `//` on; a `//` inside a string such as
/// `"https://"` cuts the line short there, which can only hide what comes after it on that line),
/// doc comments and all; a block comment's lines that begin with `*` are dropped too.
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
    let synthetic = "fn a() {\n    let c = reqwest::Client::new();\n    // reqwest::get(\"a comment is fine\")\n    let r = ureq::get(\"https://x\").call();\n    let b = ureq::Agent::config_builder().build();\n}\n";
    assert_eq!(findings(synthetic, REQWEST_FORBIDDEN), vec![(2, "reqwest::Client::new(".to_string())]);
    assert_eq!(findings(synthetic, UREQ_FORBIDDEN), vec![(4, "ureq::get(".to_string()), (5, "ureq::Agent::config_builder(".to_string())]);
}

#[test]
fn every_http_client_starts_from_the_projects_tls() {
    let files = rust_sources();
    let names: Vec<String> = files.iter().map(|p| rel(p)).collect();
    for home in [REQWEST_HOME, UREQ_HOME] {
        assert!(names.iter().any(|n| n == home), "the walk did not find {home}: the lint would see nothing");
    }
    // The homes hold the calls they wrap, so the scanner can see them where they are allowed.
    let home_src = |h: &str| fs::read_to_string(repo().join(h)).unwrap();
    assert!(home_src(REQWEST_HOME).contains("reqwest::Client::builder("), "{REQWEST_HOME} no longer builds the client: update this lint");
    assert!(home_src(UREQ_HOME).contains("ureq::Agent::config_builder("), "{UREQ_HOME} no longer builds the agents: update this lint");

    let me = "tests/http_client_lint.rs";
    let mut bad = Vec::new();
    for (path, name) in files.iter().zip(&names) {
        if name == me {
            continue;
        }
        let Ok(src) = fs::read_to_string(path) else { continue };
        if name != REQWEST_HOME {
            for (n, f) in findings(&src, REQWEST_FORBIDDEN) {
                bad.push(format!("{name}:{n}: `{f}` builds a reqwest client with no TLS provider (it panics): use humanity_protocol::http_client::client() or client_builder()"));
            }
        }
        if name != UREQ_HOME {
            for (n, f) in findings(&src, UREQ_FORBIDDEN) {
                bad.push(format!("{name}:{n}: `{f}` begins a ureq request with no TLS provider (https fails at run time): use crate::net::http::get/post/put/head, or an agent from crate::net::http::config()"));
            }
        }
    }
    assert!(bad.is_empty(), "{} HTTP client(s) built without the project's TLS:\n  {}", bad.len(), bad.join("\n  "));
}
