//! RELAY LOG PRIVACY lint (2026-12-08, the privacy review of that day).
//!
//! The relay's log (journald on a systemd install, `journalctl -u humanity-relay`) is kept with no
//! time limit of its own, so whatever a log line names stays readable to anyone with the server's
//! disk, a court order included. Until this date it wrote who a person is at every routine event:
//! "Peer connected: <key prefix> (<name>)" at every sign-in, the whole key at every disconnect, the
//! whole key and name when a device was linked or a member joined, the two people of every call
//! ("StreamOffer from <prefix> to <prefix>"), and a person's internet address beside their key
//! prefix when a limit refused them.
//!
//! THE RULE, held here for every log line under src/relay/: a routine event names nobody (no key,
//! no key prefix, no name), and a refusal names no internet address; where an operator needs to see
//! that refusals come from one place, the line carries the address's short-lived tag
//! (`client_addr::tag_for_log`: a keyed hash whose key is made at random in memory and replaced
//! every day, so a tag cannot be turned back into the address and cannot be matched across days).
//! A server's key (a federation peer) is not a person and may be named.
//!
//! What it looks for, inside each `info!`, `warn!`, `error!`, `debug!` and `trace!` (with or
//! without `tracing::`), the whole call, however many lines it spans:
//!   - in its code: one of PERSON_WORDS as a whole identifier (`public_key`, `client_ip`, ...);
//!   - in its format strings: one of them captured inline (`{public_key}`, `{client_ip:?}`) or an
//!     `ip=` label;
//!   - `key_in_log(..)` or `text::prefix(..)` of anything that is not a server's key (SERVER_KEYS).
//!
//! A line that genuinely must name a person (a moderation record: who banned whom) says why in a
//! `// log-names-person: <reason>` comment on the line of the call or the line above it. Keep these
//! few: each is a person named in a log nobody deletes.
//!
//! Seen red 2026-12-08 against the relay before the fix (this file compiled with
//! CARGO_MANIFEST_DIR at the worktree before its relay edits), quoted in the report of that work.
//!
//! Std-only, compiled standalone like the other lints (no native bin link):
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/relay_log_privacy_lint.rs

use std::fs;
use std::path::{Path, PathBuf};

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Names the relay's code gives a person's key, name or internet address.
const PERSON_WORDS: &[&str] = &[
    "public_key",
    "my_key",
    "signed_in",
    "owner_key",
    "player_key",
    "final_name",
    "display_name",
    "client_ip",
    "linked_name",
    "member_name",
    "player_name",
    "departed_name",
    "streamer_name",
    "who",
];

/// What names a person in one file only: a live stream's id is its streamer's name (found 2026-12-25, when
/// "live: '{id}' went live" had passed this lint).
const PERSON_WORDS_IN: &[(&str, &str)] = &[("src/relay/live.rs", "id")];

/// Besides PERSON_WORDS, any identifier that is `key` or ends in `_key` is a person's key, except
/// these, which hold a server's.
const SERVER_KEY_NAMES: &[&str] = &["server_key", "server_public_key"];

/// What a federation peer's key is called where the relay logs it: a server, not a person.
const SERVER_KEYS: &[&str] = &["server_id", "peer", "peer_id", "source", "source_server_id", "sid", "sid_for_read", "_sid_for_read", "conn.server_id"];

/// The macros that write to the log.
const LOG_MACROS: &[&str] = &["info!(", "warn!(", "error!(", "debug!(", "trace!("];

/// The comment that lets one call name a person.
const EXEMPT: &str = "log-names-person:";

/// Every `.rs` file under src/relay/ that is not a test file.
fn relay_sources() -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().map_or(false, |x| x == "rs") && !p.to_string_lossy().ends_with("_tests.rs") {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(&repo().join("src").join("relay"), &mut out);
    out.sort();
    out
}

fn rel(p: &Path) -> String {
    p.strip_prefix(repo()).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

/// The file's text before its test module (`#[cfg(test)]` followed by a `mod` line), with every
/// line comment blanked (from `//` outside a string to the end of the line) so a comment that
/// mentions a macro is not read as one. Line breaks are kept, so offsets still give line numbers.
fn code_of(src: &str) -> String {
    let mut cut = src.len();
    let mut at = 0;
    while let Some(i) = src[at..].find("#[cfg(test)]") {
        let after = &src[at + i + "#[cfg(test)]".len()..];
        if after.trim_start().starts_with("mod ") {
            cut = at + i;
            break;
        }
        at += i + 1;
    }
    let mut out = String::with_capacity(cut);
    for line in src[..cut].split_inclusive('\n') {
        let mut in_str = false;
        let mut esc = false;
        let mut end = line.len();
        let b = line.as_bytes();
        for k in 0..b.len() {
            let c = b[k];
            if in_str {
                if esc {
                    esc = false;
                } else if c == b'\\' {
                    esc = true;
                } else if c == b'"' {
                    in_str = false;
                }
            } else if c == b'"' {
                in_str = true;
            } else if c == b'/' && k + 1 < b.len() && b[k + 1] == b'/' {
                end = k;
                break;
            }
        }
        out.push_str(&line[..end]);
        if end < line.len() && line.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

/// The text of the call whose `(` is at `open`, up to its matching `)`, split into code and the
/// string literals inside it.
fn call_parts(code: &str, open: usize) -> (String, Vec<String>) {
    let b = code.as_bytes();
    let mut depth = 0i32;
    let mut code_part = String::new();
    let mut strings = Vec::new();
    let mut k = open;
    while k < b.len() {
        let c = b[k];
        if c == b'"' {
            let mut s = String::new();
            k += 1;
            while k < b.len() && b[k] != b'"' {
                if b[k] == b'\\' && k + 1 < b.len() {
                    s.push(b[k] as char);
                    k += 1;
                }
                s.push(b[k] as char);
                k += 1;
            }
            strings.push(s);
        } else {
            if c == b'(' {
                depth += 1;
            } else if c == b')' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            code_part.push(c as char);
        }
        k += 1;
    }
    (code_part, strings)
}

fn ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// True when `word` stands in `text` as a whole identifier (not part of a longer one, and not a
/// field after a dot such as `self.who`... which is still a person, so a field counts too).
fn has_ident(text: &str, word: &str) -> bool {
    let mut at = 0;
    while let Some(i) = text[at..].find(word) {
        let s = at + i;
        let e = s + word.len();
        let before = text[..s].chars().next_back().map_or(false, ident_char);
        let after = text[e..].chars().next().map_or(false, ident_char);
        if !before && !after {
            return true;
        }
        at = s + 1;
    }
    false
}

/// Every identifier that is `key` or ends in `_key`, in the code (not after `.`, a field or method
/// of something else, unless it is a field such as `row.public_key`, which still holds a key) or
/// captured inline in a format string (`{my_key}`).
fn key_idents(code: &str, strings: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut take = |text: &str, inline: bool| {
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if ident_char(chars[i]) && (i == 0 || !ident_char(chars[i - 1])) {
                let s = i;
                while i < chars.len() && ident_char(chars[i]) {
                    i += 1;
                }
                let w: String = chars[s..i].iter().collect();
                // `key(` is a call, and `d.key.is_some()` or `key.len()` asks about the key: none writes
                // it (`key.get(..8)` does, and counts).
                let rest: String = chars[i..].iter().take(6).collect();
                let called = rest.starts_with('(') || rest.starts_with(".is_") || rest.starts_with(".len(");
                let in_brace = !inline || (s > 0 && chars[s - 1] == '{');
                if (w == "key" || w.ends_with("_key")) && !called && in_brace && !w.starts_with(|c: char| c.is_ascii_digit()) {
                    out.push(w);
                }
            } else {
                i += 1;
            }
        }
    };
    take(code, false);
    for s in strings {
        take(s, true);
    }
    out.sort();
    out.dedup();
    out
}

/// The argument of each `name(` call in `code`, trimmed of `&` and spaces.
fn args_of(code: &str, name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(i) = code[at..].find(name) {
        let s = at + i + name.len();
        let mut depth = 1;
        let mut e = s;
        for (k, c) in code[s..].char_indices() {
            if c == '(' {
                depth += 1;
            } else if c == ')' {
                depth -= 1;
                if depth == 0 {
                    e = s + k;
                    break;
                }
            }
        }
        let arg = code[s..e].split(',').next().unwrap_or("").trim().trim_start_matches('&').trim().to_string();
        out.push(arg);
        at = s;
    }
    out
}

/// `code` with the arguments of every `name(` call taken out (the call itself stays, empty).
fn without_calls(code: &str, name: &str) -> String {
    let mut out = String::new();
    let mut rest = code;
    while let Some(i) = rest.find(name) {
        let s = i + name.len();
        out.push_str(&rest[..s]);
        let mut depth = 1;
        let mut e = rest.len();
        for (k, c) in rest[s..].char_indices() {
            if c == '(' {
                depth += 1;
            } else if c == ')' {
                depth -= 1;
                if depth == 0 {
                    e = s + k;
                    break;
                }
            }
        }
        rest = &rest[e..];
    }
    out.push_str(rest);
    out
}

/// `(line, what)` for each log call in `src`, the text of the file `name`, that names a person or an address.
fn findings(name: &str, src: &str) -> Vec<(usize, String)> {
    let code = code_of(src);
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Vec::new();
    for m in LOG_MACROS {
        let mut at = 0;
        while let Some(i) = code[at..].find(m) {
            let start = at + i;
            at = start + 1;
            // `foo_info!(` is another macro; `tracing::info!(` and ` info!(` are the log.
            if code[..start].chars().next_back().map_or(false, ident_char) {
                continue;
            }
            let line = code[..start].matches('\n').count() + 1;
            let exempt = |n: usize| n >= 1 && lines.get(n - 1).map_or(false, |l| l.contains(EXEMPT));
            if exempt(line) || exempt(line - 1) {
                continue;
            }
            let (code_part, strings) = call_parts(&code, start + m.len() - 1);
            // What goes into the tag is never written: `tag_for_log(&client_ip)` is the rule kept.
            let code_part = without_calls(&code_part, "tag_for_log(");
            let mut why = Vec::new();
            let here = PERSON_WORDS_IN.iter().filter(|(file, _)| *file == name).map(|(_, w)| w);
            for w in PERSON_WORDS.iter().chain(here) {
                let inline = strings.iter().any(|s| s.contains(&format!("{{{w}}}")) || s.contains(&format!("{{{w}:")));
                if has_ident(&code_part, w) || inline {
                    why.push(format!("`{w}`"));
                }
            }
            for k in key_idents(&code_part, &strings) {
                if !SERVER_KEY_NAMES.contains(&k.as_str()) {
                    why.push(format!("`{k}`"));
                }
            }
            if strings.iter().any(|s| s.contains("ip=")) {
                why.push("an `ip=` label".to_string());
            }
            for f in ["key_in_log(", "text::prefix("] {
                for a in args_of(&code_part, f) {
                    if !SERVER_KEYS.contains(&a.as_str()) {
                        why.push(format!("`{f}{a})`"));
                    }
                }
            }
            if !why.is_empty() {
                why.dedup();
                out.push((line, why.join(", ")));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn the_scanner_finds_what_it_looks_for() {
    let synthetic = r#"
fn a() {
    info!("Peer connected: {} ({:?})", crate::relay::handlers::federation::key_in_log(&public_key), final_name);
    // info!("a comment {public_key}") is fine
    tracing::warn!("Sign-in refused for ip={client_ip}: {words}");
    tracing::warn!("Sign-in refused for address {}: {words}", crate::relay::client_addr::tag_for_log(&client_ip));
    tracing::info!("Federation: inbound peer {} disconnected", key_in_log(&server_id));
    tracing::info!(
        "StreamOffer from {} to {}",
        humanity_core::text::prefix(&my_key, 8),
        humanity_core::text::prefix(&to, 8)
    );
    // log-names-person: a moderation record
    tracing::info!("Game-ban issued by {} against {}", key_in_log(my_key), key_in_log(&target));
    tracing::info!("who knows: a word in the words is fine");
    tracing::info!("Peer disconnected: {who}");
    my_info!(public_key);
}

#[cfg(test)]
mod tests {
    fn t() { info!("{public_key}"); }
}
"#;
    let live = "fn a() {\n    info!(\"live: '{id}' went live\");\n}\n";
    assert_eq!(findings("src/relay/live.rs", live), vec![(2, "`id`".to_string())], "a stream's id is a name");
    assert_eq!(findings("src/relay/files_page.rs", live), vec![], "an item's id is not");
    let got = findings("src/relay/a.rs", synthetic);
    let lines: Vec<usize> = got.iter().map(|(n, _)| *n).collect();
    assert_eq!(lines, vec![3, 5, 8, 16], "found {got:?}");
    assert!(got[0].1.contains("`final_name`") && got[0].1.contains("`key_in_log(public_key)`"), "{got:?}");
    assert!(got[1].1.contains("`client_ip`") && got[1].1.contains("ip="), "{got:?}");
    assert!(got[2].1.contains("`my_key`") && got[2].1.contains("`text::prefix(to)`"), "{got:?}");
    assert!(got[3].1.contains("`who`"), "{got:?}");
}

#[test]
fn the_relay_log_names_nobody_at_routine_events() {
    let files = relay_sources();
    let names: Vec<String> = files.iter().map(|p| rel(p)).collect();
    // The walk must reach the files the rule was written for, or it would see nothing.
    for must in ["src/relay/relay.rs", "src/relay/handlers/sign_ups.rs", "src/relay/live.rs", "src/relay/client_addr.rs"] {
        assert!(names.iter().any(|n| n == must), "the walk did not find {must}: the lint would see nothing");
    }
    let mut bad = Vec::new();
    // The tag that stands in for an address is where the rule says it is.
    let addr = fs::read_to_string(repo().join("src/relay/client_addr.rs")).unwrap();
    if !addr.contains("pub(crate) fn tag_for_log(") {
        bad.push("src/relay/client_addr.rs has no `pub(crate) fn tag_for_log(`, the address's stand-in in the log".to_string());
    }
    for (path, name) in files.iter().zip(&names) {
        let Ok(src) = fs::read_to_string(path) else { continue };
        for (n, what) in findings(name, &src) {
            bad.push(format!("{name}:{n}: names {what}"));
        }
    }
    assert!(
        bad.is_empty(),
        "{} relay log line(s) name a person or an internet address (say what happened, not who; a refusal may carry \
         client_addr::tag_for_log(addr); a moderation record that must name someone says why in a `// {EXEMPT} ...` comment):\n  {}",
        bad.len(),
        bad.join("\n  ")
    );
}
