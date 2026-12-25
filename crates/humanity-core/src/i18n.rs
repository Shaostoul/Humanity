//! Every word a person reads in the app, by key, from `data/i18n/<language>.json`
//! (the ELI5 mandate, docs/PRIORITIES.md TIER 3).
//!
//! Operator, 2026-10-22: "let's only focus on English for now but, make sure we
//! prep for all the other languages." So a page asks for a KEY and this module
//! answers with the words in the person's language, falling back to English for
//! any key that language has not translated yet, and to the key itself when even
//! English lacks it (which `tests/i18n_lint.rs` turns into a failing build for any
//! key written in the source). A translation is then DATA: a new
//! `data/i18n/<code>.json` beside the exe, with no code change.
//!
//! The website reads the same files through `web/shared/i18n.js` (its English is
//! `web/shared/i18n-en.js`, generated from `data/i18n/en.json` by
//! `node scripts/gen-i18n.js`), with the same keys, the same `{{name}}`
//! placeholders and the same `[[term]]` glossary marks, so one string serves both.
//!
//! ## The calls
//!
//! ```ignore
//! use crate::i18n::{t, tf, tn};
//! ui.label(t("calculator.title"));                          // "Calculator"
//! ui.label(tf("market.listing_by", &[("name", &seller)]));  // "Listed by {{name}}"
//! ui.label(tn("inventory.items", count, &[]));              // "1 item" / "3 items"
//! ```
//!
//! ## Glossary marks
//!
//! A word a newcomer may not know is marked in the string: `[[relay]]`, or
//! `[[relays|relay]]` when the shown word differs from the glossary entry. `t`
//! returns the words alone ("relays"); `t_marked` keeps the marks for
//! `widgets::glossary_text`, which underlines the word and shows its definition
//! from `data/glossary.json`, the native twin of the website's `data-term`
//! overlay. `tests/i18n_lint.rs` fails on a mark whose term the glossary lacks.
//!
//! ## A translation knows its English
//!
//! A language file may hold `made_from`: for each key, the [`fingerprint`] of the English its
//! words were made from (2026-12-21; docs/design/words-i18n.md, section 9). When the English has
//! changed since, the old translation may say something no longer true, so that key shows the
//! English until it is translated again: `node scripts/i18n-translate.js status` counts them, and
//! English may change any time without failing anything. A key with no fingerprint (a person's own
//! edit, a file that keeps none) always shows.
//!
//! ## Plurals
//!
//! `tn(key, n, vars)` reads `key.one` when `n == 1` and `key.other` otherwise,
//! with `{{n}}` set to the number. Languages with more plural forms than two will
//! need more keys; that is a change to this function and to `i18n.tn` on the web,
//! made with the first such translation.
//!
//! WHY IT LIVES IN THE CORE (the crate split's rung 0, 2026-10-31,
//! docs/design/crate-split.md): it was `gui::i18n`, and the simulation's crafting notices
//! reached up into the GUI for their words (they ask through `words` now). It is the one
//! word source for every part of the app (std, serde_json and the built-in copies of the language
//! files), so it sits at the bottom where every crate may read it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// One language: what it is called, and its words, read the first time something asks for them
/// (2026-12-21: a whole translation is as big as English, and a person reads one language, so the
/// others cost nothing but a look at who they are).
struct Lang {
    /// The file's code ("en", "es"): `meta.code`, else the file name.
    code: String,
    /// Its own name for itself ("Español"): `meta.language`.
    name: String,
    /// Who made its words: `meta.made_by` ("ai"), when the file says.
    made_by: Option<String>,
    /// Where its words are, each laid over the ones before.
    sources: Vec<Source>,
    words: OnceLock<Words>,
}

/// One copy of a language's file: the one built into the exe, or one on disk.
enum Source {
    BuiltIn(&'static str),
    File(std::path::PathBuf),
}

/// A language's words, by flattened key ("nav.home").
#[derive(Default)]
struct Words {
    /// The glossary marks taken out: what `t` returns.
    plain: HashMap<String, &'static str>,
    /// Exactly as written, marks kept: what `t_marked` returns.
    marked: HashMap<String, &'static str>,
}

/// The part of a language file that says who it is; the rest is only checked to be JSON.
#[derive(serde::Deserialize)]
struct Head {
    #[serde(default)]
    meta: Meta,
}

#[derive(Default, serde::Deserialize)]
struct Meta {
    language: Option<String>,
    code: Option<String>,
    made_by: Option<String>,
}

/// Every language this run knows, English always first (index 0, the fallback).
static CATALOG: OnceLock<Vec<Lang>> = OnceLock::new();
/// The language the person chose, as an index into `CATALOG`.
static CURRENT: AtomicUsize = AtomicUsize::new(0);

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// A test build only: the language chosen on THIS thread (2026-12-08, the first run's language
    /// step). The tests run side by side on many threads in one process, and most of them compare
    /// the English words; a test that chose Español through the process-wide [`CURRENT`] changed
    /// the words every other test read while it ran. So in a test build [`set_language`] chooses
    /// for the calling thread alone, and every lookup reads this first. A product build has no
    /// such thing: one language for the whole app.
    static CHOSEN_HERE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// The index of the language in use: the person's choice (in a test build, this thread's).
fn current() -> usize {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(i) = CHOSEN_HERE.with(|c| c.get()) {
        return i;
    }
    CURRENT.load(Ordering::Relaxed)
}
/// Keys asked for that no language has, kept so `t_dyn` can hand back a
/// `&'static str` without leaking one string per frame.
static MISSING: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();

/// The built-in copies, compiled into the exe so a data folder without
/// `i18n/` still has every word (the glossary's lesson, v0.1030).
const BUILT_IN: &[(&str, &str)] = &[
    ("en", crate::embedded_data::I18N_EN_JSON),
    ("es", crate::embedded_data::I18N_ES_JSON),
    ("fr", crate::embedded_data::I18N_FR_JSON),
    ("ja", crate::embedded_data::I18N_JA_JSON),
    ("zh", crate::embedded_data::I18N_ZH_JSON),
];

/// Take the glossary marks out of a string: `[[relays|relay]]` becomes
/// "relays", `[[relay]]` becomes "relay". Text without marks comes back as it is.
pub fn plain(marked: &str) -> String {
    let mut out = String::with_capacity(marked.len());
    for seg in segments(marked) {
        match seg {
            Segment::Text(s) => out.push_str(s),
            Segment::Term { shown, .. } => out.push_str(shown),
        }
    }
    out
}

/// A piece of a marked string: plain words, or a glossary term to underline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment<'a> {
    Text(&'a str),
    /// `shown` is what the reader sees, `term` the glossary entry it opens.
    Term { shown: &'a str, term: &'a str },
}

/// Split a marked string into its plain words and its glossary terms. An
/// unclosed `[[` is plain text, so a stray bracket never hides words.
pub fn segments(marked: &str) -> Vec<Segment<'_>> {
    let mut out = Vec::new();
    let mut rest = marked;
    while let Some(open) = rest.find("[[") {
        let Some(close_rel) = rest[open + 2..].find("]]") else { break };
        let inner = &rest[open + 2..open + 2 + close_rel];
        if open > 0 {
            out.push(Segment::Text(&rest[..open]));
        }
        let (shown, term) = match inner.split_once('|') {
            Some((s, t)) => (s, t),
            None => (inner, inner),
        };
        out.push(Segment::Term { shown, term });
        rest = &rest[open + 2 + close_rel + 2..];
    }
    if !rest.is_empty() {
        out.push(Segment::Text(rest));
    }
    out
}

/// Flatten a JSON object into dotted keys: `{"nav":{"home":"Home"}}` gives
/// ("nav.home", "Home"). Non-string leaves (numbers, arrays) are skipped: a
/// language file holds words only.
fn flatten(prefix: &str, v: &serde_json::Value, out: &mut Vec<(String, String)>) {
    match v {
        serde_json::Value::Object(map) => {
            for (k, child) in map {
                let key = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                flatten(&key, child, out);
            }
        }
        serde_json::Value::String(s) => out.push((prefix.to_string(), s.clone())),
        _ => {}
    }
}

/// Read one language from its JSON text into flattened pairs. A file that does
/// not parse yields nothing (the caller says so in the log).
fn parse_pairs(json: &str) -> Option<Vec<(String, String)>> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let mut out = Vec::new();
    flatten("", &v, &mut out);
    Some(out)
}

/// Where a language file keeps what its words were made from, beside its groups of words.
const MADE_FROM: &str = "made_from.";

/// The fingerprint of an English string: FNV-1a (32 bits) over its UTF-8 bytes, folded to 24 bits,
/// as six hex digits. A translation records the one of the English it was made from. Not for
/// security: it only answers "is this still the same sentence?". The website's twin is
/// `i18n.fingerprint` (web/shared/i18n.js); both tests read the cases in
/// scripts/tests/fixtures/i18n-fingerprint.json.
pub fn fingerprint(english: &str) -> String {
    let h = english.bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    format!("{:06x}", (h >> 24) ^ (h & 0x00ff_ffff))
}

impl Lang {
    fn new(code: &str) -> Self {
        Lang { code: code.to_string(), name: code.to_string(), made_by: None, sources: Vec::new(), words: OnceLock::new() }
    }

    /// Add one copy of the file, laid over the ones before; false (and no change) when its text
    /// is not a language file's JSON.
    fn add(&mut self, text: &str, source: Source) -> bool {
        let Ok(head) = serde_json::from_str::<Head>(text) else { return false };
        if let Some(name) = head.meta.language {
            self.name = name;
        }
        if let Some(code) = head.meta.code.filter(|c| !c.is_empty()) {
            self.code = code;
        }
        if head.meta.made_by.is_some() {
            self.made_by = head.meta.made_by;
        }
        self.sources.push(source);
        true
    }

    /// Read the words: every copy in turn, then without the ones whose English (`english`, for a
    /// language other than English) has changed or gone since they were made. Each string is leaked
    /// once: the catalog lives as long as the process, and `t` can then hand out `&'static str`
    /// that a label borrows for free every frame.
    fn read(&self, english: Option<&Words>) -> Words {
        let mut found: HashMap<String, String> = HashMap::new();
        for source in &self.sources {
            let pairs = match source {
                Source::BuiltIn(json) => parse_pairs(json),
                Source::File(path) => std::fs::read_to_string(path).ok().and_then(|text| parse_pairs(&text)),
            };
            found.extend(pairs.unwrap_or_default());
        }
        let outdated = |key: &str| -> bool {
            let (Some(en), Some(made)) = (english, found.get(&format!("{MADE_FROM}{key}"))) else { return false };
            en.marked.get(key).is_none_or(|e| fingerprint(e) != *made)
        };
        let mut words = Words::default();
        for (key, text) in &found {
            if key.starts_with(MADE_FROM) || outdated(key) {
                continue;
            }
            let marked: &'static str = Box::leak(text.clone().into_boxed_str());
            let shown: &'static str = if text.contains("[[") { Box::leak(plain(text).into_boxed_str()) } else { marked };
            words.plain.insert(key.clone(), shown);
            words.marked.insert(key.clone(), marked);
        }
        words
    }
}

/// The words of language `idx`, read the first time they are asked for.
fn words(langs: &[Lang], idx: usize) -> Option<&Words> {
    let lang = langs.get(idx)?;
    Some(lang.words.get_or_init(|| lang.read(if idx == 0 { None } else { words(langs, 0) })))
}

/// Build the catalog: the built-in copy of each language, then the file on disk
/// over it (so a hot edit or a mod wins, and a disk file from an older install
/// can never take away a word this exe knows), then any language that exists
/// only on disk (a new translation dropped into `data/i18n/`). The words
/// themselves are read later, a language at a time ([`words`]).
fn load() -> Vec<Lang> {
    let dir = crate::storage::data_dir().join("i18n");
    let mut langs: Vec<Lang> = Vec::new();
    for (code, json) in BUILT_IN {
        let mut lang = Lang::new(code);
        if !lang.add(json, Source::BuiltIn(json)) {
            log::warn!("i18n: the built-in {code}.json does not parse");
        }
        // The disk copy over it. Say so when this language has no usable file on disk: the
        // words shown are then all the copy built into the exe (the rigs look for the line).
        let path = dir.join(format!("{code}.json"));
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                if !lang.add(&text, Source::File(path.clone())) {
                    crate::embedded_data::note_unreadable(
                        &format!("i18n/{code}.json"),
                        format_args!("{} does not parse", path.display()),
                    );
                }
            }
            Err(e) => crate::embedded_data::note_builtin_copy(
                &format!("i18n/{code}.json"),
                format_args!("{} could not be read ({e})", path.display()),
            ),
        }
        langs.push(lang);
    }
    if let Ok(entries) = std::fs::read_dir(&dir) {
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for path in paths {
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
            if BUILT_IN.iter().any(|(code, _)| *code == stem) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let mut lang = Lang::new(stem);
            if lang.add(&text, Source::File(path.clone())) {
                langs.push(lang);
            } else {
                log::warn!("i18n: {} does not parse; using the built-in words", path.display());
            }
        }
    }
    // English first, always: it is the fallback every lookup ends at.
    if let Some(i) = langs.iter().position(|l| l.code == "en") {
        langs.swap(0, i);
    }
    langs
}

fn catalog() -> &'static [Lang] {
    CATALOG.get_or_init(load)
}

/// Look `key` up in language `idx`, then English. `None` when neither has it.
fn lookup(langs: &[Lang], idx: usize, key: &str, marked: bool) -> Option<&'static str> {
    let pick = |w: &Words| if marked { w.marked.get(key).copied() } else { w.plain.get(key).copied() };
    words(langs, idx).and_then(pick).or_else(|| words(langs, 0).and_then(pick))
}

/// The words for `key` in the person's language, glossary marks taken out.
/// Falls back to English, then to the key itself (never blank, never a panic:
/// a missing word shows its key, which a person can report).
pub fn t(key: &'static str) -> &'static str {
    lookup(catalog(), current(), key, false).unwrap_or(key)
}

/// The words for `key` in the language `code`, whichever the person reads: a sign in a street is written in several.
/// `None` when there is no such language, or it lacks the key.
pub fn t_in(code: &str, key: &str) -> Option<&'static str> {
    let langs = catalog();
    let at = langs.iter().position(|l| l.code == code)?;
    words(langs, at)?.plain.get(key).copied()
}

/// `t` for a key built at run time (`format!("nav.{id}")`). Same answer; a
/// key no language has is kept once rather than leaked every frame.
pub fn t_dyn(key: &str) -> &'static str {
    if let Some(s) = lookup(catalog(), current(), key, false) {
        return s;
    }
    let missing = MISSING.get_or_init(|| Mutex::new(HashMap::new()));
    let mut map = missing.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = map.get(key) {
        return *s;
    }
    let s: &'static str = Box::leak(key.to_string().into_boxed_str());
    map.insert(key.to_string(), s);
    s
}

/// The words for `key` with their `[[term]]` glossary marks kept, for
/// `widgets::glossary_text`.
pub fn t_marked(key: &'static str) -> &'static str {
    lookup(catalog(), current(), key, true).unwrap_or(key)
}

/// `t_marked` for a key read from data at run time (a tour step's words in
/// `data/onboarding/tour.json`). A key no language has shows as itself, kept
/// once as `t_dyn` keeps it.
pub fn t_marked_dyn(key: &str) -> &'static str {
    match lookup(catalog(), current(), key, true) {
        Some(s) => s,
        None => t_dyn(key),
    }
}

/// True when English (and so every language, through the fallback) has `key`.
pub fn has(key: &str) -> bool {
    lookup(catalog(), 0, key, false).is_some()
}

/// Put values into `{{name}}` placeholders. A placeholder with no value given
/// stays as written, so a missing value is visible rather than silently empty.
///
/// WHERE A VALUE MEETS CHINESE (2026-12-22). Chinese stands without a space beside Chinese and with
/// one beside a Latin letter or a number, and whoever translated the line could not know which the
/// value would be: "对方的许可已在 {{day}} 到期" was drawn "12 月 21 日 到期", and "下一船{{when}}后到"
/// "下一船6 天后到". So the space at that seam follows what the value turned out to be. Only a line
/// whose own words are Chinese (or Japanese, for the space taken out) is touched. The website does the
/// same (`fillVars`, web/shared/i18n.js; both pass scripts/tests/fixtures/i18n-seams.json).
pub fn fill(template: &str, vars: &[(&str, &dyn std::fmt::Display)]) -> String {
    use crate::text::{unspaced, wide};
    let spaced = |c: char| (c.is_alphanumeric() && !unspaced(c)) || c == '%';
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    // The last letter of the value just put in, until the words after it are.
    let mut after: Option<char> = None;
    while let Some(open) = rest.find("{{") {
        let Some(close_rel) = rest[open + 2..].find("}}") else { break };
        let name = &rest[open + 2..open + 2 + close_rel];
        let words = &rest[..open];
        push_after(&mut out, words, after.take(), &spaced);
        match vars.iter().find(|(n, _)| *n == name) {
            Some((_, v)) => {
                let value = v.to_string();
                if let Some(first) = value.chars().next() {
                    let mut before = words.chars().rev();
                    match (before.next(), before.next()) {
                        (Some(' '), Some(c)) if unspaced(c) && wide(first) => {
                            out.pop();
                        }
                        (Some(c), _) if unspaced(c) && spaced(first) && chinese() => out.push(' '),
                        _ => {}
                    }
                }
                out.push_str(&value);
                after = value.chars().next_back();
            }
            None => {
                out.push_str("{{");
                out.push_str(name);
                out.push_str("}}");
            }
        }
        rest = &rest[open + 2 + close_rel + 2..];
    }
    push_after(&mut out, rest, after, &spaced);
    out
}

/// `fill`'s words after a value that ended in `last`, with the space between them as `fill` says.
fn push_after(out: &mut String, words: &str, last: Option<char>, spaced: &dyn Fn(char) -> bool) {
    use crate::text::{unspaced, wide};
    let mut next = words.chars();
    match (last, next.next(), next.next()) {
        (Some(last), Some(' '), Some(c)) if wide(last) && unspaced(c) => out.push_str(words.trim_start_matches(' ')),
        (Some(last), Some(c), _) if spaced(last) && unspaced(c) && chinese() => {
            out.push(' ');
            out.push_str(words);
        }
        _ => out.push_str(words),
    }
}

/// The person reads Chinese, which puts a space between its own characters and Latin letters.
/// Japanese does not.
fn chinese() -> bool {
    language().starts_with("zh")
}

/// `t` with `{{name}}` placeholders filled: `tf("x.by", &[("name", &who)])`.
pub fn tf(key: &'static str, vars: &[(&str, &dyn std::fmt::Display)]) -> String {
    fill(t(key), vars)
}

/// A count: `key.one` when `n == 1`, `key.other` otherwise, with `{{n}}` set
/// to the number and any other placeholders from `vars`.
pub fn tn(key: &'static str, n: i64, vars: &[(&str, &dyn std::fmt::Display)]) -> String {
    let form = if n == 1 { "one" } else { "other" };
    let full = format!("{key}.{form}");
    let mut all: Vec<(&str, &dyn std::fmt::Display)> = vec![("n", &n)];
    all.extend_from_slice(vars);
    fill(t_dyn(&full), &all)
}

/// A list in words, "A", "A and B", "A, B and C", in the person's language: the items are
/// joined by `common.list_separator` and the last by `common.list_and` (`{{rest}}`, `{{last}}`).
/// The one list joiner, so a translation changes every list at once (2026-12-15: the Safety page's
/// reach lines and the recovery section each had their own English ", " and " and ").
pub fn list_and<S: AsRef<str>>(words: &[S]) -> String {
    match words {
        [] => String::new(),
        [one] => one.as_ref().to_string(),
        [rest @ .., last] => {
            let rest: Vec<&str> = rest.iter().map(AsRef::as_ref).collect();
            tf("common.list_and", &[("rest", &rest.join(t("common.list_separator"))), ("last", &last.as_ref())])
        }
    }
}

// Pieces and sentences joined as the language joins them, shared with the server's build.
pub use crate::words::{add_sentence, aside, clauses, known, labelled, sentences, sentences_of};

/// Choose the language by code ("es"). False (and no change) for a code no
/// file provides. The choice is the person's; `config.rs` keeps it.
pub fn set_language(code: &str) -> bool {
    match catalog().iter().position(|l| l.code == code) {
        Some(i) => {
            // A test build chooses for the calling thread alone (`CHOSEN_HERE` says why).
            #[cfg(any(test, feature = "test-support"))]
            CHOSEN_HERE.with(|c| c.set(Some(i)));
            #[cfg(not(any(test, feature = "test-support")))]
            CURRENT.store(i, Ordering::Relaxed);
            true
        }
        None => false,
    }
}

/// The code of the language in use ("en").
pub fn language() -> &'static str {
    let langs = catalog();
    langs.get(current()).or_else(|| langs.first()).map(|l| l.code.as_str()).unwrap_or("en")
}

/// Every language this run can show, as (code, its own name), English first:
/// the Settings picker's list. A new `data/i18n/<code>.json` appears here with
/// no code change.
pub fn languages() -> Vec<(&'static str, &'static str)> {
    catalog().iter().map(|l| (l.code.as_str(), l.name.as_str())).collect()
}

/// How much of English a language has translated, as (translated, total), for
/// the Settings picker ("Español, 12 of 340 translated"). A line whose English
/// changed since is not counted: it shows in English.
pub fn coverage(code: &str) -> (usize, usize) {
    coverage_in(catalog(), code)
}

fn coverage_in(langs: &[Lang], code: &str) -> (usize, usize) {
    let Some(en) = words(langs, 0) else { return (0, 0) };
    let counted = |w: &Words| w.plain.keys().filter(|k| !k.starts_with("meta.") && en.plain.contains_key(*k)).count();
    let done = langs.iter().position(|l| l.code == code).and_then(|i| words(langs, i)).map_or(0, counted);
    (done, counted(en))
}

/// Who made the words of the language in use, when its file says: "ai" for a translation AI made
/// (`meta.made_by`), which the language choice then says beside it. `None` for English.
pub fn made_by() -> Option<&'static str> {
    catalog().get(current()).and_then(|l| l.made_by.as_deref())
}

/// Which of `codes` (the language files' codes, "en", "es", a future "pt-BR") best fits `wanted`:
/// the languages a device or a browser names, most wanted first, as language tags ("es-MX",
/// "zh-Hant-TW") or as a Linux locale name ("es_MX.UTF-8"). For each wanted language in turn: a
/// file of exactly that tag, then the file of its language alone ("es" for "es-MX"), then any file
/// of the same language ("pt-BR" for "pt-PT"). `None` when no file fits any of them. The first
/// run's language step preselects with it (2026-12-08, gap C10 (b) of docs/design/mobile-pilot.md).
///
/// The website's twin is `i18n.matchLanguage` (web/shared/i18n.js); both tests read the cases in
/// scripts/tests/fixtures/language-match.json, so the two apps cannot disagree about a device.
pub fn match_language<S: AsRef<str>>(wanted: &[S], codes: &[&str]) -> Option<usize> {
    // "es_MX.UTF-8@euro" -> "es-mx": the encoding and the modifier say nothing about the language.
    let norm = |s: &str| -> String { s.split(['.', '@']).next().unwrap_or("").trim().replace('_', "-").to_ascii_lowercase() };
    let codes: Vec<String> = codes.iter().map(|c| norm(c)).collect();
    let primary = |tag: &str| -> String { tag.split('-').next().unwrap_or("").to_string() };
    for w in wanted {
        let w = norm(w.as_ref());
        // "C" and "POSIX" are a Linux machine with no language set, not a language.
        if w.is_empty() || w == "c" || w == "posix" {
            continue;
        }
        // The tag, then the tag with its last part taken off, and so on ("zh-hant-tw", "zh-hant",
        // "zh"): the "Lookup" of RFC 4647, section 3.4, so a Traditional Chinese phone finds a
        // Traditional Chinese file before the Simplified one.
        let mut tag = w.clone();
        loop {
            if let Some(i) = codes.iter().position(|c| *c == tag) {
                return Some(i);
            }
            match tag.rfind('-') {
                Some(cut) => tag.truncate(cut),
                None => break,
            }
        }
        // Then any file of the same language ("pt-br" for "pt-pt").
        let lang = primary(&w);
        if let Some(i) = codes.iter().position(|c| primary(c) == lang) {
            return Some(i);
        }
    }
    None
}

/// The languages this device's owner set, most wanted first, as the system gives them ("es-MX").
/// Empty when the system says none. Windows: the display languages (GetUserPreferredUILanguages).
/// Android: the phone's language (`Locale.getDefault()`, platform/android_jni.rs). Elsewhere (Linux,
/// macOS started from a terminal): the locale's environment, in GNU gettext's order.
pub fn device_languages() -> Vec<String> {
    #[cfg(all(windows, feature = "native"))]
    {
        let found = windows_languages();
        if !found.is_empty() {
            return found;
        }
    }
    #[cfg(all(target_os = "android", feature = "native"))]
    {
        match crate::platform::android_jni::device_language() {
            Ok(tag) if !tag.is_empty() => return vec![tag],
            Ok(_) => {}
            Err(e) => log::info!("i18n: Android did not say the phone's language ({e})"),
        }
    }
    env_languages(|k| std::env::var(k).ok())
}

/// The languages a locale's environment names, in GNU gettext's order: `LANGUAGE` (a list, by
/// colons), then the first of `LC_ALL`, `LC_MESSAGES` and `LANG` that is set. `var` reads one
/// variable, so a test can hand in its own.
fn env_languages(var: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(list) = var("LANGUAGE") {
        out.extend(list.split(':').filter(|s| !s.trim().is_empty()).map(|s| s.trim().to_string()));
    }
    if let Some(v) = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| var(k)).find(|v| !v.trim().is_empty()) {
        out.push(v.trim().to_string());
    }
    out
}

/// Windows' display languages for this user, most wanted first ("es-MX"): Settings, Time and
/// language, Language. Empty when Windows refuses (then the environment is asked).
#[cfg(all(windows, feature = "native"))]
fn windows_languages() -> Vec<String> {
    use windows::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    let mut count = 0u32;
    let mut len = 0u32;
    // SAFETY: the first call passes no buffer and only writes the length it needs (in UTF-16 units,
    // the list's ending included); the second passes a buffer of exactly that length.
    unsafe {
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, None, &mut len).is_err() || len == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u16; len as usize];
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, Some(windows::core::PWSTR(buf.as_mut_ptr())), &mut len).is_err() {
            return Vec::new();
        }
        // A list of names each ended by a 0, the whole list by another.
        buf.split(|&c| c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect()
    }
}

/// The language file that best fits this device's languages ([`match_language`] over
/// [`device_languages`]), as its code; `None` when none fits (the first run then keeps English).
pub fn device_choice() -> Option<&'static str> {
    let langs = catalog();
    let codes: Vec<&str> = langs.iter().map(|l| l.code.as_str()).collect();
    match_language(&device_languages(), &codes).map(|i| langs[i].code.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list reads "A", "A and B", "A, B and C" in English, from the two words in en.json.
    #[test]
    fn a_list_joins_with_the_languages_own_words() {
        assert_eq!(list_and::<&str>(&[]), "");
        assert_eq!(list_and(&["Calls"]), "Calls");
        assert_eq!(list_and(&["Calls", "Trades"]), "Calls and Trades");
        assert_eq!(list_and(&[String::from("Ann"), String::from("Ben"), String::from("Cy")]), "Ann, Ben and Cy");
    }

    /// A catalog built from strings, so these tests never touch the
    /// process-wide language the rest of the suite reads.
    fn catalog_of(files: &[(&str, &'static str)]) -> Vec<Lang> {
        files
            .iter()
            .map(|(code, json)| {
                let mut l = Lang::new(code);
                assert!(l.add(json, Source::BuiltIn(json)), "test json parses");
                l
            })
            .collect()
    }

    /// Both apps make the same fingerprint of the same English (the website's twin reads the same
    /// cases, scripts/tests/i18n-translate.test.js), so a line outdated in one is in the other.
    #[test]
    fn the_fingerprint_is_the_websites() {
        let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/i18n-fingerprint.json")).expect("the cases");
        let cases: HashMap<String, String> = serde_json::from_str(&text).expect("the cases parse");
        assert!(cases.len() >= 5);
        for (english, want) in &cases {
            assert_eq!(&fingerprint(english), want, "{english:?}");
        }
    }

    /// A translation made from English that has since changed shows the English, not the old
    /// sentence, and is not counted as translated; so does one whose English is gone. A line that
    /// does not say what it was made from always shows.
    #[test]
    fn a_translation_whose_english_changed_shows_the_english() {
        // The fingerprints of "Kept 30 days" (since changed to 7), "Home" (unchanged) and "Gone".
        let langs = catalog_of(&[
            ("en", r#"{"a":{"kept":"Kept 7 days","home":"Home","own":"Mine"}}"#),
            ("zh", r#"{"meta":{"code":"zh","made_by":"ai"},"a":{"kept":"保存 30 天","home":"首页","own":"我的","gone":"没了"},
                "made_from":{"a":{"kept":"a8214f","home":"f50efc","gone":"000001"}}}"#),
        ]);
        assert_eq!(fingerprint("Kept 30 days"), "a8214f");
        assert_eq!(lookup(&langs, 1, "a.kept", false), Some("Kept 7 days"), "an outdated line shows the English");
        assert_eq!(lookup(&langs, 1, "a.home", false), Some("首页"));
        assert_eq!(lookup(&langs, 1, "a.own", false), Some("我的"), "no fingerprint: a person's own words stay");
        assert_eq!(lookup(&langs, 1, "a.gone", false), None);
        assert_eq!(lookup(&langs, 1, "made_from.a.home", false), None, "a fingerprint is not a word");
        assert_eq!(coverage_in(&langs, "zh"), (2, 3));
        assert_eq!(langs[1].made_by.as_deref(), Some("ai"));
    }

    /// A language nobody chose is not read: only what it is called.
    #[test]
    fn a_language_is_read_when_it_is_asked_for() {
        let langs = catalog_of(&[("en", r#"{"a":{"b":"B"}}"#), ("es", r#"{"meta":{"language":"Español"},"a":{"b":"Be"}}"#)]);
        assert_eq!(langs[1].name, "Español");
        assert_eq!(lookup(&langs, 0, "a.b", false), Some("B"));
        assert!(langs[1].words.get().is_none(), "Spanish was read for a person reading English");
        assert_eq!(lookup(&langs, 1, "a.b", false), Some("Be"));
    }

    /// THE FALLBACK (operator 2026-10-22: English now, every language ready). A
    /// language that has not translated a key shows the English words, never the
    /// key and never a blank; a key no language has shows the key.
    #[test]
    fn a_missing_word_falls_back_to_english_then_to_the_key() {
        let langs = catalog_of(&[
            ("en", r#"{"nav":{"home":"Home","files":"Files"},"only":{"english":"Only in English"}}"#),
            ("es", r#"{"nav":{"home":"Inicio"}}"#),
        ]);
        assert_eq!(lookup(&langs, 1, "nav.home", false), Some("Inicio"), "a translated word is the translation");
        assert_eq!(lookup(&langs, 1, "only.english", false), Some("Only in English"), "an untranslated word is English");
        assert_eq!(lookup(&langs, 1, "nav.files", false), Some("Files"));
        assert_eq!(lookup(&langs, 1, "no.such.key", false), None, "no language has it: the caller shows the key");
        assert_eq!(lookup(&langs, 7, "nav.home", false), Some("Home"), "an index past the end reads English");
    }

    /// The SHIPPED files: every language the exe carries falls back to English
    /// for each key it lacks, so a person who picks Español sees every page whole.
    #[test]
    fn every_shipped_language_shows_every_english_key() {
        let langs = catalog_of(BUILT_IN);
        let en_keys: Vec<&String> = words(&langs, 0).expect("English").plain.keys().collect();
        assert!(en_keys.len() > 40, "English has {} keys", en_keys.len());
        for (i, lang) in langs.iter().enumerate() {
            for k in &en_keys {
                let got = lookup(&langs, i, k, false);
                assert!(got.is_some_and(|s| !s.is_empty()), "{}: key {k} shows nothing", lang.code);
            }
        }
        // And at least one shipped translation really is used (not English everywhere).
        let es = langs.iter().position(|l| l.code == "es").expect("es ships");
        assert_eq!(lookup(&langs, es, "nav.home", false), Some("Inicio"));
    }

    #[test]
    fn marks_are_taken_out_for_plain_and_kept_for_marked() {
        let langs = catalog_of(&[("en", r#"{"a":{"b":"Your words go to a [[relay]], then to the [[peers|peer]]."}}"#)]);
        assert_eq!(lookup(&langs, 0, "a.b", false), Some("Your words go to a relay, then to the peers."));
        assert_eq!(lookup(&langs, 0, "a.b", true), Some("Your words go to a [[relay]], then to the [[peers|peer]]."));
        assert_eq!(
            segments("a [[relays|relay]] b"),
            vec![Segment::Text("a "), Segment::Term { shown: "relays", term: "relay" }, Segment::Text(" b")]
        );
        assert_eq!(plain("an [[unclosed mark"), "an [[unclosed mark", "an unclosed mark stays as written");
    }

    #[test]
    fn placeholders_fill_and_a_missing_value_stays_visible() {
        let n = 3;
        assert_eq!(fill("{{n}} items for {{who}}", &[("n", &n), ("who", &"Ann")]), "3 items for Ann");
        assert_eq!(fill("Hello {{who}}", &[]), "Hello {{who}}");
        assert_eq!(fill("no placeholders", &[("x", &1)]), "no placeholders");
    }

    /// The same cases as the website's (scripts/tests/i18n-web.test.js). Seen red with the seam left
    /// as the translator wrote it: "对方的许可已在 12 月 21 日 到期。".
    #[test]
    fn a_value_meets_chinese_with_a_space_only_beside_latin() {
        let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/i18n-seams.json")).expect("the cases");
        let cases: serde_json::Value = serde_json::from_str(&text).unwrap();
        let cases = cases["cases"].as_array().unwrap();
        assert!(cases.len() >= 12, "the cases are there: {}", cases.len());
        for c in cases {
            let s = |k: &str| c[k].as_str().unwrap();
            assert!(set_language(s("lang")), "{} is a language", s("lang"));
            let vars: Vec<(&str, &dyn std::fmt::Display)> =
                c["vars"].as_object().unwrap().iter().map(|(k, v)| (k.as_str(), v.as_str().map(|v| Box::leak(Box::new(v)) as &dyn std::fmt::Display).unwrap())).collect();
            assert_eq!(fill(s("words"), &vars), s("said"), "{}: {}", s("lang"), s("words"));
        }
        set_language("en");
    }

    /// The real `t` reads the shipped English (this test does not change the
    /// language, so it is safe beside the others).
    #[test]
    fn t_reads_the_shipped_english() {
        assert_eq!(t("nav.home"), "Home");
        assert_eq!(t("no.such.key.anywhere"), "no.such.key.anywhere");
        assert!(languages().first().is_some_and(|(c, _)| *c == "en"), "English is listed first");
        assert!(languages().iter().any(|(c, _)| *c == "es"));
    }

    /// Every placeholder in the English words is `{{name}}`, the form `fill` replaces: a `{name}`
    /// reaches the screen as written. Found 2026-11-12 (shadows rung 1b): Settings > Graphics > Room
    /// light shadows showed "Up to {lights} room lights with shadows, each face up to {face}
    /// texels..." on every level line, the card line and the "Now:" line, since rung 1 shipped. Seen
    /// red first on those words: "words with a single-brace placeholder", the four
    /// graphics.local_shadows keys (level, card, card_warn, now).
    #[test]
    fn every_placeholder_is_double_braced() {
        let json = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/i18n/en.json")).expect("en.json readable");
        let pairs = parse_pairs(&json).expect("en.json parses");
        let single = |s: &str| -> bool {
            let b = s.as_bytes();
            (0..b.len()).any(|i| {
                b[i] == b'{'
                    && (i == 0 || b[i - 1] != b'{')
                    && b.get(i + 1).is_some_and(|c| c.is_ascii_lowercase() || *c == b'_')
                    && s[i + 1..].find('}').is_some_and(|end| {
                        let name = &s[i + 1..i + 1 + end];
                        name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') && !s[i + 1 + end + 1..].starts_with('}')
                    })
            })
        };
        let bad: Vec<&str> = pairs.iter().filter(|(_, v)| single(v)).map(|(k, _)| k.as_str()).collect();
        assert!(bad.is_empty(), "words with a single-brace placeholder (write {{{{name}}}}): {bad:?}");
    }

    /// The first run's preselection (2026-12-08, gap C10 (b)): the cases both apps' tests read, so
    /// the website's `i18n.matchLanguage` (scripts/tests/first-run-language-web.test.js) and this
    /// cannot disagree. Seen red 2026-12-08 with the tag-shortening loop taken out (only the whole
    /// tag, then any file of the language): "zh-Hant-TW" chose "zh", the Simplified file listed
    /// first, not "zh-Hant".
    #[test]
    fn a_device_language_picks_the_closest_language_file() {
        let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/language-match.json")).expect("read the shared cases");
        let v: serde_json::Value = serde_json::from_str(&text).expect("the cases are JSON");
        let codes: Vec<&str> = v["codes"].as_array().expect("codes").iter().map(|c| c.as_str().expect("a code")).collect();
        let cases = v["cases"].as_array().expect("cases");
        assert!(cases.len() >= 10, "the shared cases are nearly empty");
        for case in cases {
            let wanted: Vec<&str> = case["wanted"].as_array().expect("wanted").iter().map(|w| w.as_str().expect("a tag")).collect();
            let got = match_language(&wanted, &codes).map(|i| codes[i]);
            assert_eq!(got, case["want"].as_str(), "for {wanted:?}");
        }
    }

    /// A Linux machine's languages, in GNU gettext's order.
    #[test]
    fn the_environment_names_its_languages_in_gettexts_order() {
        let env = |pairs: &'static [(&'static str, &'static str)]| move |k: &str| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string());
        assert_eq!(env_languages(env(&[("LANGUAGE", "fr:de"), ("LANG", "es_MX.UTF-8")])), vec!["fr", "de", "es_MX.UTF-8"]);
        assert_eq!(env_languages(env(&[("LC_ALL", "ja_JP.UTF-8"), ("LANG", "en_US.UTF-8")])), vec!["ja_JP.UTF-8"], "LC_ALL wins over LANG");
        assert_eq!(env_languages(env(&[("LC_ALL", ""), ("LANG", "en_US.UTF-8")])), vec!["en_US.UTF-8"], "an empty one is not set");
        assert!(env_languages(env(&[])).is_empty());
    }

    /// In a test build a language chosen on one thread is that thread's alone, so a test that
    /// picks Español never changes the words the tests beside it read. Seen red 2026-12-08 with
    /// `set_language` storing the process-wide choice: the other thread read "Inicio".
    #[test]
    fn a_test_threads_language_is_its_own() {
        assert!(set_language("es"));
        assert_eq!(language(), "es");
        assert_eq!(t("nav.home"), "Inicio", "chosen on this thread, used on this thread");
        let elsewhere = std::thread::spawn(|| (language(), t("nav.home"))).join().expect("the other thread ran");
        assert_eq!(elsewhere, ("en", "Home"), "another thread still reads English");
        assert!(set_language("en"));
        assert!(!set_language("no-such-language"), "a code no file provides is refused");
        assert_eq!(language(), "en");
    }

    /// Windows names this user's display languages as language tags ("en-US"), at least one: the
    /// two calls to GetUserPreferredUILanguages agree on the length and the list splits into names.
    #[cfg(all(windows, feature = "native"))]
    #[test]
    fn windows_names_its_display_languages() {
        let found = windows_languages();
        assert!(!found.is_empty(), "Windows named no display language");
        for tag in &found {
            assert!(!tag.is_empty() && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'), "{tag:?} is not a language tag");
        }
    }
}
