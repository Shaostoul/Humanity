//! The longer texts in the person's language (2026-12-21, docs/design/words-i18n.md section 10): the
//! dictionary, the help topics, the how-tos, the Library's documents, and any other words that live
//! in a data file of their own rather than in `data/i18n/en.json`.
//!
//! **A translation is a file beside the English, never in it.** `data/glossary.json` in Chinese is
//! `data/i18n/zh/glossary.json`: the same path under the language's folder. The English file stays
//! the one source, with its ids, its links, its numbers and (for a how-to) its reviewed hash; the
//! translation holds only words, each with the fingerprint of the English it was made from
//! (`i18n::fingerprint`). Laid over the English as a file is read, a line whose English has changed
//! is left in English, by the same rule as the app's own words (`i18n.rs`). A language with no such
//! file, or a person reading English, costs one failed look for the file.
//!
//! The website's twin is `web/shared/i18n.js` (`texts`, `textsOf`), held equal to this by
//! `scripts/tests/fixtures/i18n-texts.json`. `scripts/i18n-translate.js` writes the files.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::RwLock;

use crate::i18n::{fingerprint, language};

/// A translated data file: `words` by the place in the English file (see [`walk`]), and the
/// fingerprint of the English each was made from.
#[derive(serde::Deserialize, Default)]
struct Overlay {
    #[serde(default)]
    words: HashMap<String, String>,
    #[serde(default)]
    made_from: HashMap<String, String>,
}

/// `file` (under `data/`, forward slashes) in the person's language, when there is one.
fn read(file: &str) -> Option<String> {
    let code = language();
    if code == "en" {
        return None;
    }
    std::fs::read_to_string(crate::storage::data_dir().join("i18n").join(code).join(file)).ok()
}

/// A JSON data file's text in the person's language: `english` as it is when there is nothing to
/// lay over it. Call it between reading the file and parsing it, so whatever parses it, and
/// whatever it says when the English does not parse, stays as it was.
pub fn json<'a>(file: &str, english: &'a [u8]) -> Cow<'a, [u8]> {
    let Some(text) = read(file) else { return Cow::Borrowed(english) };
    let Ok(mut value) = serde_json::from_slice::<serde_json::Value>(english) else { return Cow::Borrowed(english) };
    match serde_json::from_str::<Overlay>(&text) {
        Ok(over) => lay_json(&over, &mut value),
        Err(e) => log::warn!("i18n: data/i18n/{}/{file} does not parse ({e}); showing the English", language()),
    }
    Cow::Owned(value.to_string().into_bytes())
}

/// A Markdown data file in the person's language, section by section. One AI translated says so
/// under its title, and that the English original is the one that counts (2026-12-21): the Library
/// holds the privacy policy and the content rules.
pub fn markdown(file: &str, english: String) -> String {
    let Some(text) = read(file) else { return english };
    let laid = lay_markdown(&text, &english);
    if crate::i18n::made_by() == Some("ai") {
        with_note(&laid, &english, crate::i18n::t("library.translated_by_ai"))
    } else {
        laid
    }
}

/// `laid` with `note` as a quote under its title, unless every section still shows in English.
fn with_note(laid: &str, english: &str, note: &str) -> String {
    if laid.trim() == sections(english).join("\n\n") {
        return laid.to_string();
    }
    match laid.split_once('\n') {
        Some((title, rest)) if title.starts_with("# ") => format!("{title}\n\n> {note}\n{rest}"),
        _ => format!("> {note}\n\n{laid}"),
    }
}

/// Something made from a data file's words, once for each language asked for: read on the first
/// call after a language is chosen, then kept as long as the app runs, as the words of `i18n.rs`
/// are, so choosing a language shows it at once and going back costs nothing.
// reuse: read once per run and language, like the words themselves; nothing in the game changes it.
pub struct PerLanguage<T: 'static>(RwLock<Vec<(&'static str, &'static T)>>);

impl<T> PerLanguage<T> {
    pub const fn new() -> Self {
        PerLanguage(RwLock::new(Vec::new()))
    }

    /// The one for the language in use, made by `load` the first time.
    pub fn get(&self, load: impl FnOnce() -> T) -> &'static T {
        let code = language();
        let kept = |all: &[(&'static str, &'static T)]| all.iter().find(|(c, _)| *c == code).map(|(_, t)| *t);
        if let Some(t) = kept(&self.0.read().unwrap_or_else(|e| e.into_inner())) {
            return t;
        }
        let made: &'static T = Box::leak(Box::new(load()));
        let mut all = self.0.write().unwrap_or_else(|e| e.into_inner());
        // Another thread may have made it meanwhile: everyone uses the first.
        if let Some(t) = kept(&all) {
            return t;
        }
        all.push((code, made));
        made
    }
}

impl<T> Default for PerLanguage<T> {
    fn default() -> Self {
        Self::new()
    }
}

fn lay_json(over: &Overlay, english: &mut serde_json::Value) {
    walk(&mut String::new(), english, &mut |at, text| {
        let Some(words) = over.words.get(at) else { return };
        // No fingerprint: words someone wrote on their own computer, which always show.
        if over.made_from.get(at).is_none_or(|made| *made == fingerprint(text)) {
            *text = words.clone();
        }
    });
}

/// Every string of a JSON file with its place: the keys on the way to it joined by `/`, and for a
/// thing in a list its own `id` (or `file`) where it has one, its number otherwise, so
/// `terms/sheave/definition` and `steps/heat/text` stay true when something is added above them.
fn walk(at: &mut String, value: &mut serde_json::Value, each: &mut dyn FnMut(&str, &mut String)) {
    use serde_json::Value;
    let mut step = |at: &mut String, name: &str, child: &mut Value| {
        let end = at.len();
        if end > 0 {
            at.push('/');
        }
        at.push_str(name);
        walk(at, child, each);
        at.truncate(end);
    };
    match value {
        Value::String(text) => each(at, text),
        Value::Object(map) => {
            for (name, child) in map.iter_mut() {
                step(at, name, child);
            }
        }
        Value::Array(list) => {
            for (i, child) in list.iter_mut().enumerate() {
                let own = ["id", "file"].iter().find_map(|k| child.get(k)?.as_str()).map(str::to_string);
                step(at, &own.unwrap_or_else(|| i.to_string()), child);
            }
        }
        _ => {}
    }
}

/// A document cut at its `## ` headings: what stands before the first one, then each heading with
/// what follows it. A line inside a code fence is never a heading.
fn sections(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![String::new()];
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        if !fenced && line.starts_with("## ") {
            out.push(String::new());
        }
        let last = out.last_mut().expect("one section at least");
        last.push_str(line);
        last.push('\n');
    }
    out.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

/// What stands above each section of a translated document: the fingerprint of the English section
/// it was made from, then that section's heading for whoever translates it, in a comment no reader
/// sees.
const MADE_FROM: &str = "<!-- made_from ";

/// The English document's sections in the English order, each in the translation where one was made
/// from exactly these words, in English where not.
fn lay_markdown(translated: &str, english: &str) -> String {
    let mut made: HashMap<&str, String> = HashMap::new();
    for part in translated.split(MADE_FROM).skip(1) {
        if let Some((print, words)) = part.split_once("-->") {
            made.insert(print.split_whitespace().next().unwrap_or_default(), words.trim().replace("\r\n", "\n"));
        }
    }
    let mut out = String::with_capacity(english.len());
    for section in sections(english) {
        out.push_str(made.get(fingerprint(&section).as_str()).unwrap_or(&section));
        out.push_str("\n\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cases both apps answer the same (scripts/tests/i18n-texts.test.js reads the same file).
    #[test]
    fn a_text_is_laid_over_as_the_website_lays_it() {
        let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/i18n-texts.json"));
        let cases: serde_json::Value = serde_json::from_str(text).expect("the cases parse");
        let json = cases["json"].as_array().expect("json cases");
        let markdown = cases["markdown"].as_array().expect("markdown cases");
        assert!(json.len() > 1 && markdown.len() > 1, "cases of both kinds");
        for case in json {
            let mut got = case["english"].clone();
            lay_json(&serde_json::from_value(case["translated"].clone()).expect("a translated file"), &mut got);
            assert_eq!(got, case["shown"], "{}", case["why"]);
        }
        for case in markdown {
            let words = |k: &str| case[k].as_array().expect("lines").iter().map(|l| l.as_str().expect("a line")).collect::<Vec<_>>().join("\n");
            let laid = lay_markdown(&words("translated"), &words("english"));
            assert_eq!(laid.trim(), words("shown"), "{}", case["why"]);
            assert_eq!(with_note(&laid, &words("english"), "By AI.").trim(), words("noted"), "noted: {}", case["why"]);
        }
    }

    #[test]
    fn each_language_keeps_its_own() {
        static KEPT: PerLanguage<String> = PerLanguage::new();
        let ask = |code: &str| {
            assert!(crate::i18n::set_language(code));
            KEPT.get(|| format!("made for {code}"))
        };
        assert_eq!(ask("en"), "made for en");
        assert_eq!(ask("zh"), "made for zh");
        assert_eq!(ask("en"), "made for en");
        crate::i18n::set_language("en");
    }

    #[test]
    fn english_is_left_as_it_is() {
        crate::i18n::set_language("en");
        assert!(matches!(json("glossary.json", b"{ \"terms\" : {} }"), Cow::Borrowed(_)));
        assert_eq!(markdown("library/x.md", "as\r\nit is".into()), "as\r\nit is");
    }
}
