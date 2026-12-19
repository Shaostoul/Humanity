//! Terminology lint (2026-09-29): the words people read about their account.
//!
//! Operator decisions, 2026-09-29:
//!
//!   * **"recovery phrase", never "seed phrase".** The 24 words that back up an
//!     account are its recovery phrase. "Seed" is kept for plant seeds and
//!     world seeds, so a newcomer never meets one word meaning two things.
//!     (The in-app dictionary's Recovery Phrase entry is the one place that
//!     says crypto wallets call it a seed phrase, for people who have heard
//!     that name elsewhere.)
//!   * **"no sign-up", never "no account(s)".** People do have an account:
//!     it is theirs, a key on their own device, and the app says "your
//!     account" (export, erase). What they do not do is sign up with anyone:
//!     no email, no phone number, no password held by a company. Saying "no
//!     account" also hides the one thing they must know, that only their
//!     recovery phrase gets them back in.
//!
//! And one page name (operator, 2026-10-19: "What do you think about changing the name of media
//! to files"): the page people put their pictures, videos, models, sounds and other files on is
//! **Files**, no longer Media (the developer's data browser and Shared Files became its places the
//! same day). Its old action words are retired as quoted text (right after a quote mark or a tag's
//! `>`): "Add to Media", "Put on Media", "Remove from Media", "Media on <host>" and the like. Only
//! quoted, so a comment may still say how things were. "Settings > Media" (video on in-world
//! screens) and the playback engine `src/media/` are another thing and keep their name.
//!
//! Scans what people read: the native UI (`src/gui/`), the website (`web/`),
//! the help, dictionary, onboarding and wallet data, the user, website,
//! mission and outreach docs (not posts already published or applications
//! already sent: those are records), and the README. Code names, element ids
//! and saved-file fields (`seed_phrase_visible`, `seed-phrase-overlay`) are
//! not words people read and do not match: only the spaced phrase does.
//!
//! Escape hatch: `terminology-exempt` on the line, for a quotation or a
//! sentence that is genuinely about something else.
//!
//! Std-only, compiled standalone like the other lints:
//!   CARGO_MANIFEST_DIR=<repo> rustc --test --edition 2021 tests/terminology_lint.rs

use std::fs;
use std::path::{Path, PathBuf};

const EXEMPT: &str = "terminology-exempt";

/// Directories and files scanned, relative to the repo root.
const SCAN: &[&str] = &[
    "src/gui",
    "web",
    "data/help",
    "data/glossary.json",
    "data/onboarding",
    "data/wallet",
    "data/ai/onboarding.json",
    "data/admin/ops_registry.json",
    "data/language/acronyms.json",
    "docs/user",
    "docs/website",
    "docs/mission",
    "docs/outreach",
    "README.md",
    "CREDITS.md",
];
/// Phrases where "seed" can only mean the account's key (2026-10-10). Kept specific so a plant's
/// or a world's seed never matches.
const ACCOUNT_SEED: &[&str] = &[
    "24-word seed",
    "12-word seed",
    "splits your seed",
    "existing seed",
    "recover from seed",
    "restore from seed",
    "your seed is",
    "contains your seed",
    "holds your seed",
    "your current seed",
    "back up your seed",
    "backup your seed",
];
/// The Files page's old words (Media until 2026-10-19), each with the words that replaced it.
/// Matched only as quoted text: see [`quotes_retired_media_words`].
const RETIRED_MEDIA_PAGE: &[(&str, &str)] = &[
    ("Add to Media", "Add to Files"),
    ("Put on Media", "Put on the Files page"),
    ("Put it on Media", "Put it on the Files page"),
    ("Remove from Media", "Remove from Files"),
    ("Removed from Media", "Removed from Files"),
    ("On Media since", "On the Files page since"),
    ("Drop to upload to Media", "Drop to upload to Files"),
    ("Media on ", "Files on "),
];
/// Records, not copy: what was posted or sent stays as it was.
const SKIP: &[&str] = &["docs/outreach/posts", "docs/outreach/applications"];
/// Page names retired from the app (GitHub issue 19, 2026-12-17, BUG-540), each with what a person
/// finds now: a server's federation key is in Server settings, under Federation (it was the Host
/// Node page), and the identity is under Settings > Account (it was Settings > Identity). Matched on
/// every line of the app's code and its word list, comments included, since a comment that names a
/// page sends the next reader to look for it; `terminology-exempt` on a line that must quote one.
const RETIRED_PAGE_NAMES: &[(&str, &str)] = &[
    ("Host Node", "Server settings, under Federation (where a server's federation key is), or the Servers page's \"Host a node on this PC\""),
    ("Settings > Identity", "Settings > Account"),
    ("Settings &gt; Identity", "Settings &gt; Account"),
];
/// Where those names are looked for: everything the app is built from, and its words.
const RETIRED_PAGE_SCAN: &[&str] = &["src", "crates", "web", "data/i18n/en.json"];

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn wanted(p: &Path) -> bool {
    matches!(
        p.extension().and_then(|e| e.to_str()),
        Some("rs") | Some("html") | Some("js") | Some("json") | Some("md") | Some("ron") | Some("csv")
    )
}

fn walk(root: &Path, p: &Path, out: &mut Vec<PathBuf>) {
    let rel = p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/");
    if SKIP.iter().any(|s| rel == *s || rel.starts_with(&format!("{s}/"))) {
        return;
    }
    if p.is_dir() {
        if let Ok(rd) = fs::read_dir(p) {
            for e in rd.flatten() {
                walk(root, &e.path(), out);
            }
        }
    } else if wanted(p) {
        out.push(p.to_path_buf());
    }
}

/// The first retired Files-page phrase `line` shows as quoted text, with its replacement: the
/// phrase right after `"`, `'`, a backtick or a tag's `>` (a string in the code, or text in a
/// page). A comment naming `media.rs` or the `/media` address never matches.
fn quotes_retired_media_words(line: &str) -> Option<(&'static str, &'static str)> {
    // Every retired phrase contains "Media", so most lines stop here. Then each phrase is
    // found and the byte before it read, rather than building the 32 quoted needles for
    // every line: that made this the slowest lint by far (24 s of a 30 s `just lints` run,
    // measured 2026-10-22). Same matches as before (the matcher test below).
    if !line.contains("Media") {
        return None;
    }
    RETIRED_MEDIA_PAGE
        .iter()
        .copied()
        .find(|(old, _)| line.match_indices(old).any(|(i, _)| i > 0 && matches!(line.as_bytes()[i - 1], b'"' | b'\'' | b'`' | b'>')))
}

/// "no account" or "no accounts" as words (not "no accountability").
fn says_no_account(lower: &str) -> bool {
    let mut from = 0;
    while let Some(i) = lower[from..].find("no account") {
        let end = from + i + "no account".len();
        let rest = &lower[end..];
        let next = rest.chars().next();
        let plural = rest.starts_with('s') && !rest[1..].chars().next().map_or(false, |c| c.is_alphabetic());
        if plural || !next.map_or(false, |c| c.is_alphabetic()) {
            return true;
        }
        from = end;
    }
    false
}

/// No retired page name is left in the app's code or words (BUG-540). Red first, 2026-12-17,
/// against the tree as GitHub issue 19 found it: eight lines, the issue's seven and a comment beside
/// `/server-add-key` in relay.rs that it missed.
#[test]
fn retired_page_names_are_gone_from_the_code() {
    let root = project_root();
    let mut files = Vec::new();
    for s in RETIRED_PAGE_SCAN {
        walk(&root, &root.join(s), &mut files);
    }
    assert!(files.len() > 1000, "the lint found only {} files: is CARGO_MANIFEST_DIR the repo?", files.len());
    let mut bad: Vec<String> = Vec::new();
    for f in &files {
        let Ok(text) = fs::read_to_string(f) else { continue };
        for (n, line) in text.lines().enumerate() {
            if line.contains(EXEMPT) {
                continue;
            }
            if let Some((old, new)) = RETIRED_PAGE_NAMES.iter().find(|(old, _)| line.contains(old)) {
                bad.push(format!("{}:{}: \"{old}\" -> {new}", f.strip_prefix(&root).unwrap_or(f).display(), n + 1));
            }
        }
    }
    assert!(bad.is_empty(), "retired page names in the app ({}):\n  {}", bad.len(), bad.join("\n  "));
}

#[test]
fn account_words_are_the_plain_ones() {
    let root = project_root();
    let mut files = Vec::new();
    for s in SCAN {
        walk(&root, &root.join(s), &mut files);
    }
    assert!(files.len() > 50, "the lint found only {} files: is CARGO_MANIFEST_DIR the repo?", files.len());
    let mut bad: Vec<String> = Vec::new();
    for f in &files {
        let Ok(text) = fs::read_to_string(f) else { continue };
        for (n, line) in text.lines().enumerate() {
            if line.contains(EXEMPT) {
                continue;
            }
            let lower = line.to_lowercase();
            // The file's name, made only when a line is reported (it was made for every line).
            let rel = || f.strip_prefix(&root).unwrap_or(f).display().to_string();
            // The dictionary's one deliberate mention of the other name.
            let alias = lower.contains("wallets call this a seed phrase");
            if !alias && (lower.contains("seed phrase") || lower.contains("seed-phrase ")) {
                bad.push(format!("{}:{}: \"seed phrase\" -> say \"recovery phrase\"", rel(), n + 1));
            }
            // The chat command was renamed with the phrase (/seed -> /recovery);
            // a tip that still names the old one sends people to "Unknown
            // command" (review of 2026-09-29).
            if lower.contains("<code>/seed</code>") || lower.contains("'/seed'") || lower.contains("\"/seed\"") {
                bad.push(format!("{}:{}: the chat command is /recovery now, not /seed", rel(), n + 1));
            }
            // "Seed" alone for the account key (2026-10-10): the Settings page still said "a fresh
            // 24-word seed" and "recover an existing seed" after "seed phrase" was retired. These
            // phrases only ever mean the account's key, never a plant or a world seed.
            if !alias && ACCOUNT_SEED.iter().any(|p| lower.contains(p)) {
                bad.push(format!("{}:{}: \"seed\" for the account key -> say \"recovery phrase\" (or \"key\")", rel(), n + 1));
            }
            if says_no_account(&lower) {
                bad.push(format!("{}:{}: \"no account\" -> say \"no sign-up\" (people do have an account; it is theirs)", rel(), n + 1));
            }
            if let Some((old, new)) = quotes_retired_media_words(line) {
                bad.push(format!("{}:{}: \"{old}\" -> say \"{new}\" (the Media page is the Files page since 2026-10-19)", rel(), n + 1));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "\n\n[FAIL] {} line(s) use words the operator retired (2026-09-29, 2026-10-19):\n  {}\n\n\
         \"recovery phrase\", never \"seed phrase\" (seed means plant and world seeds);\n\
         \"no sign-up\", never \"no account\"; the Files page, never the Media page.\n\
         A genuine quotation or an unrelated use: put `terminology-exempt` on the line.\n",
        bad.len(),
        bad.join("\n  ")
    );
}

#[test]
fn the_media_page_matcher_reads_quoted_words_only() {
    assert_eq!(quotes_retired_media_words(r#"Button::primary("Add to Media")"#), Some(("Add to Media", "Add to Files")));
    assert_eq!(quotes_retired_media_words("a.textContent = 'Put on Media';"), Some(("Put on Media", "Put on the Files page")));
    assert_eq!(quotes_retired_media_words("<h2>Media on united-humanity.us</h2>"), Some(("Media on ", "Files on ")));
    assert_eq!(quotes_retired_media_words(r#"format!("Media on {host}")"#), Some(("Media on ", "Files on ")));
    assert_eq!(quotes_retired_media_words(r#""Add to Files""#), None, "the new words pass");
    assert_eq!(quotes_retired_media_words("// media.rs draws the page; GuiPage::Files"), None, "code names pass");
    assert_eq!(quotes_retired_media_words(r#"("Settings > Media", SettingsCategory::Media)"#), None, "Settings > Media is another thing");
}

#[test]
fn the_no_account_matcher_reads_words() {
    assert!(says_no_account("no account needed"));
    assert!(says_no_account("no accounts, no tracking"));
    assert!(says_no_account("there is no account."));
    assert!(!says_no_account("no accountability here"));
    assert!(!says_no_account("your account export"));
}
