// A SIGNED REQUEST NEVER READS ITS KEY OR SIGNATURE FROM THE QUERY STRING (BUG-518, 2026-12-11).
//
// A Dilithium3 public key (3,904 hex characters) plus its signature (about 6,600) make an address of
// about 10 KB. nginx's default `large_client_header_buffers` (4 8k) refuses that with 414 URI Too Long
// before the relay sees the request, so four routes that read `key`, `timestamp` and `sig` from
// `Query<...>` could not work on the live site: the vault read, the system-profile read, the review
// delete and the order cancel of the player trades of the time (the website's vault restore and
// system-profile download among them). They take a JSON body now (`api::SignedBody`); the website half is held by
// scripts/tests/signed-in-body-web.test.js.
//
// HOW A NEW ROUTE COMPLIES: take the signed fields with `Json(body): Json<...>` (a POST for a read,
// as `vault_sync_read` and `post_admin_stats` do; a DELETE with a body for a delete, as
// `delete_listing_review` does), never `Query(q): Query<...>`.
//
// WHAT IT SCANS: every .rs file under src/relay/ (test files too, so a test never builds the old
// shape). For each `Query(<name>)` extractor, the function it belongs to (up to the next function
// start) must not pass `<name>.` to a `signed_request::check...` call.
//
// RED EVIDENCE (2026-12-11): compiled with CARGO_MANIFEST_DIR at a copy of src/relay/ from 4240ffc8f
// (before the fix), it failed naming src/relay/api.rs (`vault_sync_get`, `system_profile_get`) and
// src/relay/api_market.rs (`delete_listing_review`, `cancel_trade_order`). LIMIT: it follows the
// fields only within one function, so the old `get_admin_stats`, which handed its query to a shared
// helper that did the check, passed it; a route like that needs a reviewer's eye.
//
// Run alone: CARGO_MANIFEST_DIR='C:\Humanity' rustc --test --edition 2021 -A warnings
// tests/signed_query_lint.rs -o t.exe && ./t.exe

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Where each function in `src` starts: a line whose first word (after `pub`, `pub(crate)`,
/// `async`) is `fn`.
fn fn_starts(src: &str) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut at = 0;
    for line in src.split_inclusive('\n') {
        let mut rest = line.trim_start();
        for prefix in ["pub(crate) ", "pub(super) ", "pub ", "async "] {
            if let Some(r) = rest.strip_prefix(prefix) {
                rest = r;
            }
        }
        if let Some(r) = rest.strip_prefix("async ") {
            rest = r;
        }
        if rest.starts_with("fn ") {
            starts.push(at);
        }
        at += line.len();
    }
    starts
}

/// The names bound by `Query(<name>)` extractors at or after `from`, with their positions.
fn query_bindings(src: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let mut search = 0;
    while let Some(i) = src[search..].find("Query(") {
        let at = search + i;
        search = at + "Query(".len();
        // A pattern `Query(name)`, not a type `Query<...>` or a call `Query(token(seed))`.
        let rest = &src[search..];
        let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        if name.is_empty() || !rest[name.len()..].starts_with(')') {
            continue;
        }
        // Only an extractor: `Query(name): Query<`.
        let after = rest[name.len() + 1..].trim_start();
        if after.starts_with(": Query<") || after.starts_with(":Query<") {
            found.push((at, name));
        }
    }
    found
}

/// Each function in `src` that reads a signed request's fields from the query string, by the name
/// it binds.
fn offenders(src: &str) -> Vec<String> {
    let starts = fn_starts(src);
    let mut out = Vec::new();
    for (at, name) in query_bindings(src) {
        let begin = starts.iter().rev().find(|s| **s <= at).copied().unwrap_or(0);
        let end = starts.iter().find(|s| **s > at).copied().unwrap_or(src.len());
        let body = &src[begin..end];
        let mut search = 0;
        while let Some(i) = body[search..].find("signed_request::check") {
            let call = &body[search + i..];
            let args = &call[..call.find(';').unwrap_or(call.len())];
            if args.contains(&format!("{name}.")) {
                let fn_line = body.lines().next().unwrap_or("").trim().to_string();
                out.push(fn_line);
                break;
            }
            search += i + 1;
        }
    }
    out
}

#[test]
fn the_scanner_finds_the_old_shape_and_passes_the_new() {
    let old = r#"
pub async fn vault_sync_get(
    state: State<Arc<RelayState>>,
    Query(q): Query<VaultSyncQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    crate::relay::signed_request::check(&state, &q.key, q.timestamp, &q.sig, "x", "vault_sync").await?;
    Ok(())
}
"#;
    assert_eq!(offenders(old).len(), 1, "the old query-string read is caught");
    let new = r#"
pub async fn vault_sync_read(
    state: State<Arc<RelayState>>,
    Json(q): Json<SignedBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    crate::relay::signed_request::check(&state, &q.key, q.timestamp, &q.sig, "x", "vault_sync").await?;
    Ok(())
}
"#;
    assert!(offenders(new).is_empty(), "a JSON body passes");
    let unsigned = r#"
pub async fn get_listings(
    State(state): State<Arc<RelayState>>,
    Query(query): Query<ListingsQuery>,
) -> Json<Value> {
    let item = query.category.unwrap_or_default();
    Json(json!({}))
}

pub async fn other(Json(q): Json<SignedBody>) {
    crate::relay::signed_request::check(&state, &q.key, q.timestamp, &q.sig, "x", "y").await?;
}
"#;
    assert!(offenders(unsigned).is_empty(), "an unsigned query, and another function's signed body, pass");
}

#[test]
fn no_relay_route_reads_signed_fields_from_the_query_string() {
    let mut files = Vec::new();
    rust_files(&root().join("src").join("relay"), &mut files);
    assert!(files.len() > 50, "the relay's sources are found ({} files)", files.len());
    let mut problems = Vec::new();
    for f in files {
        let src = fs::read_to_string(&f).unwrap_or_default();
        for fn_line in offenders(&src) {
            let rel = f.strip_prefix(root()).unwrap_or(&f).to_string_lossy().replace('\\', "/");
            problems.push(format!("{rel}: {fn_line}"));
        }
    }
    assert!(
        problems.is_empty(),
        "these read a signed request's key or signature from the query string, which nginx refuses at \
         about 10 KB (BUG-518); take them as Json(body): Json<api::SignedBody> instead \
         (tests/signed_query_lint.rs):\n  {}",
        problems.join("\n  ")
    );
}
