//! SERVER LINK lint (2026-12-14; docs/design/base-service.md, section 8, prep A, seam 3).
//!
//! WHY: the base-service split runs the game as a second program that never holds a socket of its
//! own: it reaches a server through the base service, over the pipe, carrying the same messages. That
//! is one change in one place only if the desktop app already reaches a server's message socket ONE
//! way, the server link `WsClient` (src/net/ws_client.rs). Its callers see only two channels of JSON
//! frames; `WsClient::connect_identifying` is the one place that chooses how they travel (today a
//! thread running `run_connection` over a WebSocket; at rung 1, the pipe as well).
//!
//! WHAT THIS HOLDS: in the desktop app's code (src/ outside src/relay/, and crates/*/src), a
//! WebSocket is opened only in OPENERS, each with its reason. A second message client (the unused
//! `NetClient` of src/net/client.rs, removed the day this lint was written) cannot come back without
//! a line added here on purpose. Test code is skipped: a test may open a socket to a test server.
//! HTTP has its own one-client lint (tests/http_client_lint.rs).
//!
//! The scanner is run on a synthetic source first (a positive control), and every opener must be
//! found by the walk and must hold the call it is allowed, so a walk that stopped seeing a folder,
//! or an opener that moved, cannot pass.
//!
//! Std-only, compiled standalone like the other lints (no native bin link):
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/server_link_lint.rs

use std::fs;
use std::path::{Path, PathBuf};

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The files that may open a WebSocket, each with its reason.
const OPENERS: &[(&str, &str)] = &[
    ("src/net/ws_client.rs", "the server link: every message to and from a server"),
    ("src/net/live.rs", "Studio's Go Live: one video stream to the relay's /ws/live/pub, not messages"),
    ("src/net/live_viewer.rs", "watching a live stream: one video stream from /ws/live/sub, not messages"),
];

/// The spellings that open a WebSocket.
const OPENS: &[&str] = &[
    "tungstenite::connect(",
    "tungstenite::client(",
    "tungstenite::client_tls(",
    "tungstenite::client_tls_with_config(",
    "tungstenite::client::connect(",
    "tungstenite::client::connect_with_config(",
    "connect_async(",
    "connect_async_tls_with_config(",
    "client_async(",
];

fn desktop_sources() -> Vec<PathBuf> {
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
    if let Ok(rd) = fs::read_dir(repo().join("crates")) {
        for e in rd.flatten() {
            if e.path().is_dir() {
                walk(&e.path().join("src"), &mut out);
            }
        }
    }
    out.retain(|p| !rel(p).starts_with("src/relay/"));
    out.sort();
    out
}

fn rel(p: &Path) -> String {
    p.strip_prefix(repo()).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

fn is_test_file(rel: &str) -> bool {
    rel.ends_with("_tests.rs") || rel.ends_with("/tests.rs") || rel.contains("/tests/") || rel.contains("crossing_tests") || rel.ends_with("ui_snapshots.rs")
}

/// `src`'s lines without line comments and without its inline test modules (`#[cfg(test)]` then
/// `mod name {`, skipped to the closing brace), each with its line number.
fn code_lines(src: &str) -> Vec<(usize, String)> {
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Vec::new();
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
        let l = lines[i];
        let t = l.trim_start();
        if !(t.starts_with('*') || t.starts_with("/*")) {
            let code = match l.find("//") {
                Some(at) => &l[..at],
                None => l,
            };
            out.push((i + 1, code.to_string()));
        }
        i += 1;
    }
    out
}

/// `(line, spelling)` for each WebSocket open in `src`'s code.
fn opens_in(src: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (n, line) in code_lines(src) {
        for o in OPENS {
            if line.contains(o) {
                out.push((n, o.to_string()));
            }
        }
    }
    out
}

#[test]
fn the_scanner_finds_what_it_looks_for() {
    let synthetic = "fn a() {\n    let s = tungstenite::connect(&url);\n    // tungstenite::connect(\"a comment is fine\")\n    let t = tokio_tungstenite::connect_async(u).await;\n}\n#[cfg(test)]\nmod tests {\n    fn t() { let s = tungstenite::connect(&u); }\n}\n";
    assert_eq!(opens_in(synthetic), vec![(2, "tungstenite::connect(".to_string()), (4, "connect_async(".to_string())]);
}

#[test]
fn every_server_socket_opens_through_the_server_link() {
    let files = desktop_sources();
    let names: Vec<String> = files.iter().map(|p| rel(p)).collect();
    // Every opener is seen by the walk and still holds its open, so the lint cannot pass blind.
    for (home, why) in OPENERS {
        assert!(names.iter().any(|n| n == home), "the walk did not find {home} ({why}): the lint would see nothing there");
        let src = fs::read_to_string(repo().join(home)).unwrap();
        assert!(!opens_in(&src).is_empty(), "{home} no longer opens a WebSocket: take it off OPENERS ({why})");
    }
    let mut wrong = Vec::new();
    for (p, name) in files.iter().zip(&names) {
        if is_test_file(name) || OPENERS.iter().any(|(h, _)| h == name) {
            continue;
        }
        let Ok(src) = fs::read_to_string(p) else { continue };
        for (line, spelling) in opens_in(&src) {
            wrong.push(format!("{name}:{line}: {spelling}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "a WebSocket opened outside the server link (src/net/ws_client.rs, WsClient) and the named video streams:\n  {}\n\
         Reach a server through WsClient; a new kind of stream gets a line in OPENERS with its reason \
         (docs/design/base-service.md, prep A, seam 3).",
        wrong.join("\n  ")
    );
}
