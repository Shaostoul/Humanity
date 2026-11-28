//! Nothing routes to the Trade page, or to the old Real and Profile-alias names, again
//! (2026-11-27, the page audit's leftovers, docs/design/page-audit-2026-11-24.md).
//!
//! The operator chose one Market (2026-11-24: "Let's go with Market."): the Trade page joined the
//! Market page in both apps, and its address `/trade` went with no redirect (CLAUDE.md,
//! 2026-10-19: "I'd rather sync the names now while no one is using HOS"). The same day the
//! `GuiPage::Profile` alias was deleted and the page it forwarded to, `GuiPage::Real`, took the
//! name people see. A name or an address that comes back by accident (a menu row copied from an
//! old branch, a link in a page, an nginx location) would bring a dead page or a second name
//! back with it, so this holds the line:
//!
//! 1. `enum GuiPage` has no `Trade` and no `Real` variant, and no code names `GuiPage::Trade` or
//!    `GuiPage::Real` (comments may tell the history).
//! 2. The old files are gone: `src/gui/pages/trade.rs`, `src/gui/pages/real.rs`,
//!    `web/pages/trade.html`, `web/pages/trade-app.js`.
//! 3. No page of the website, no menu file and no server file routes the address `/trade`
//!    (`/api/trade/...`, the order book's REST routes, names the trade records and stays).
//! 4. The menu file has no Trade entry and no page id `trade` or `real`; the dispatch table gives
//!    no page the id `trade` or `real`.
//!
//! Std-only, compiled standalone like the other lints (`just lints`):
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/market_merge_lint.rs
//!
//! SEEN RED (2026-11-27), each break made in the tree and put back: the website's mobile hub link
//! `mobileLink('/trade', 'Trade')` restored in web/shared/shell.js failed check 3 ("web/shared/
//! shell.js:... routes /trade"); a `Trade,` variant added to `enum GuiPage` failed check 1
//! ("GuiPage still has a Trade variant"); the navigation.json item `{"id": "trade", ... "page":
//! "trade", "web": "/trade"}` restored failed checks 3 and 4.

use std::fs;
use std::path::{Path, PathBuf};

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn files_under(dir: &Path, exts: &[&str], out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name == "vendor" || name == "node_modules" || name == "target" {
                continue;
            }
            files_under(&p, exts, out);
        } else if p.extension().and_then(|x| x.to_str()).is_some_and(|x| exts.contains(&x)) {
            out.push(p);
        }
    }
}

/// A line that is only a comment (Rust `//`, JS `//` or a block comment's ` * ` line).
fn comment_line(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("//") || t.starts_with("/*") || t.starts_with("* ") || t == "*" || t.starts_with("<!--")
}

/// Where `line` routes the address `/trade`: an occurrence of `/trade` with a quote, a bracket,
/// a space or `=` before it and a quote, `?`, `#`, `)`, `;`, a space or the line's end after it.
/// `/api/trade/...`, `/trades` and `trade-app` paths do not match.
fn routes_trade(line: &str) -> bool {
    let b = line.as_bytes();
    let needle = b"/trade";
    let mut i = 0;
    while i + needle.len() <= b.len() {
        if &b[i..i + needle.len()] == needle {
            let before = if i == 0 { b' ' } else { b[i - 1] };
            let after = b.get(i + needle.len()).copied();
            let opens = matches!(before, b'"' | b'\'' | b'(' | b' ' | b'=' | b'`' | b'\t');
            let closes = match after {
                None => true,
                Some(c) => matches!(c, b'"' | b'\'' | b'?' | b'#' | b')' | b';' | b' ' | b'`' | b'\r' | b'\t' | b'{'),
            };
            if opens && closes {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn gui_page_variants() -> Vec<String> {
    let src = fs::read_to_string(repo().join("src/gui/mod.rs")).expect("read src/gui/mod.rs");
    let start = src.find("pub enum GuiPage").expect("GuiPage enum present");
    let body_start = src[start..].find('{').expect("enum opens") + start + 1;
    let body_end = src[body_start..].find("\n}").expect("enum closes") + body_start;
    src[body_start..body_end]
        .lines()
        .map(str::trim)
        .filter(|t| !t.is_empty() && !t.starts_with("//") && !t.starts_with('#'))
        .map(|t| t.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>())
        .filter(|n| n.chars().next().is_some_and(|c| c.is_ascii_uppercase()))
        .collect()
}

#[test]
fn guipage_has_no_trade_or_real_and_no_code_names_them() {
    let variants = gui_page_variants();
    assert!(variants.len() > 30, "sanity: found {} GuiPage variants", variants.len());
    for gone in ["Trade", "Real"] {
        assert!(!variants.iter().any(|v| v == gone), "GuiPage still has a {gone} variant: the page merged away on 2026-11-27");
    }
    assert!(variants.iter().any(|v| v == "Profile") && variants.iter().any(|v| v == "Market"), "Profile and Market are pages");
    let mut rs = Vec::new();
    files_under(&repo().join("src"), &["rs"], &mut rs);
    files_under(&repo().join("crates"), &["rs"], &mut rs);
    let mut hits = Vec::new();
    for f in &rs {
        let text = fs::read_to_string(f).unwrap_or_default();
        for (n, line) in text.lines().enumerate() {
            if comment_line(line) {
                continue;
            }
            for gone in ["GuiPage::Trade", "GuiPage::Real"] {
                if let Some(at) = line.find(gone) {
                    let next = line[at + gone.len()..].chars().next();
                    if !next.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                        hits.push(format!("{}:{}: {}", f.strip_prefix(repo()).unwrap_or(f).display(), n + 1, line.trim()));
                    }
                }
            }
        }
    }
    assert!(hits.is_empty(), "code names a page that merged away (use GuiPage::Market or GuiPage::Profile):\n{}", hits.join("\n"));
}

#[test]
fn the_old_page_files_are_gone() {
    for f in ["src/gui/pages/trade.rs", "src/gui/pages/real.rs", "web/pages/trade.html", "web/pages/trade-app.js"] {
        assert!(!repo().join(f).exists(), "{f} is back: the Trade page is part of the Market, and Real is the Profile page (profile_page.rs)");
    }
}

#[test]
fn nothing_routes_the_trade_address() {
    let mut files = Vec::new();
    files_under(&repo().join("web"), &["html", "js", "xml", "json"], &mut files);
    files_under(&repo().join("scripts/nginx"), &["conf"], &mut files);
    for f in ["data/gui/navigation.json", "data/site/page_meta.json", "scripts/preview-server.js"] {
        files.push(repo().join(f));
    }
    let mut hits = Vec::new();
    for f in &files {
        let Ok(text) = fs::read_to_string(f) else { continue };
        for (n, line) in text.lines().enumerate() {
            if !comment_line(line) && routes_trade(line) {
                hits.push(format!("{}:{} routes /trade: {}", f.strip_prefix(repo()).unwrap_or(f).display(), n + 1, line.trim()));
            }
        }
    }
    assert!(hits.is_empty(), "the address /trade is gone (2026-11-27, no redirect): the Market holds the trades.\n{}", hits.join("\n"));
}

#[test]
fn the_menu_and_the_dispatch_name_no_trade_or_real_page() {
    let nav = fs::read_to_string(repo().join("data/gui/navigation.json")).expect("read navigation.json");
    for bad in ["\"id\": \"trade\"", "\"page\": \"trade\"", "\"page\": \"real\"", "\"id\": \"profile_alias\""] {
        assert!(!nav.contains(bad), "data/gui/navigation.json holds {bad}: the Trade page and the Profile alias are gone");
    }
    let dispatch = fs::read_to_string(repo().join("src/gui/dispatch.rs")).expect("read dispatch.rs");
    for bad in ["=> \"trade\"", "=> \"real\""] {
        assert!(!dispatch.contains(bad), "src/gui/dispatch.rs gives a page the id {bad}");
    }
}

#[test]
fn the_route_reader_finds_routes_and_leaves_the_api_alone() {
    // Each able to fail: the reader itself.
    assert!(routes_trade("      mobileLink('/trade',     'Trade') +"));
    assert!(routes_trade("<a href=\"/trade\">Trade</a>"));
    assert!(routes_trade("        { \"id\": \"t\", \"web\": \"/trade\" }"));
    assert!(routes_trade("    location = /trade {"));
    assert!(routes_trade("location.href = '/trade?x=1';"));
    assert!(!routes_trade("  fetch('/api/trade/orders?item_type=' + x)"));
    assert!(!routes_trade("<script src=\"/pages/trade-app.js\"></script>"));
    assert!(!routes_trade("route(\"/api/trade/history\")"));
    assert!(!routes_trade("the /trades list"));
    assert!(comment_line("  // the address /trade went"));
    assert!(comment_line(" * The address /trade is gone"));
    assert!(!comment_line("  mobileLink('/trade', 'Trade')"));
}
