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

/// A data file's text in the person's language, by the kind of file it is. The one loader of such
/// files, `embedded_data::load_data_or_embedded`, calls it between reading a file and parsing it;
/// a file read some other way goes through `data_words::text`, which calls it too.
pub(crate) fn data<'a>(file: &str, english: &'a [u8]) -> Cow<'a, [u8]> {
    match file.rsplit_once('.').map(|(_, kind)| kind) {
        Some("json") => json(file, english),
        Some("csv" | "ron") => table(file, english),
        _ => Cow::Borrowed(english),
    }
}

/// A JSON data file's text in the person's language: `english` as it is when there is nothing to
/// lay over it, so whatever parses it, and whatever it says when the English does not parse, stays
/// as it was.
pub fn json<'a>(file: &str, english: &'a [u8]) -> Cow<'a, [u8]> {
    let Some(text) = read(file) else { return Cow::Borrowed(english) };
    let Ok(mut value) = serde_json::from_slice::<serde_json::Value>(english) else { return Cow::Borrowed(english) };
    match serde_json::from_str::<Overlay>(&text) {
        Ok(over) if over.words.is_empty() && is_own_list(&text) => return Cow::Owned(text.into_bytes()),
        Ok(over) => lay_json(&over, &mut value),
        Err(e) => log::warn!("i18n: data/i18n/{}/{file} does not parse ({e}); showing the English", language()),
    }
    Cow::Owned(value.to_string().into_bytes())
}

/// A language's file with no `words` in it is that language's own list, not a translation of the
/// English one (front_door/search_words.json), and stands in its place whole, as on the website
/// (web/shared/i18n.js `texts`).
fn is_own_list(text: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(text).is_ok_and(|v| v.get("words").is_none())
}

/// A CSV or RON data file in the person's language (2026-12-22): the items', recipes', plants' and
/// quests' names and descriptions. Every registry reads its words already in the person's language,
/// and no page asks for a translation. The words are `data/i18n/<code>/<file>.json`, each under its field and its
/// own English (`"name/Iron Ingot": "铁锭"`), so a row keeps its translation wherever it moves, and one
/// whose English changes shows the English. Ids, numbers and every other field stay as they are.
fn table<'a>(file: &str, english: &'a [u8]) -> Cow<'a, [u8]> {
    let Some(translated) = read(&format!("{file}.json")) else { return Cow::Borrowed(english) };
    let Ok(text) = std::str::from_utf8(english) else { return Cow::Borrowed(english) };
    match serde_json::from_str::<Overlay>(&translated) {
        Ok(over) => Cow::Owned(lay_table(&over, file, text).into_bytes()),
        Err(e) => {
            log::warn!("i18n: data/i18n/{}/{file}.json does not parse ({e}); showing the English", language());
            Cow::Borrowed(english)
        }
    }
}

/// `english`, one string of the CSV or RON file `file`, in the person's language: for a string that
/// did not come from reading the file, because a server's answer or a list kept in English carries it
/// (2026-12-22). None where the file is not translated or does not know the string. A string two
/// fields of a file translate differently takes the first field's words by name, so it never changes
/// from one run to the next.
pub(crate) fn said(file: &str, english: &str) -> Option<String> {
    type Known = HashMap<String, String>;
    // reuse: read once per run, language and file, like the words themselves; nothing in the game changes it.
    static KNOWN: std::sync::RwLock<Vec<(&'static str, String, Known)>> = std::sync::RwLock::new(Vec::new());
    let code = language();
    if code == "en" {
        return None;
    }
    let of = |all: &[(&'static str, String, Known)]| all.iter().find(|(c, f, _)| *c == code && f == file).map(|(_, _, known)| known.get(english).cloned());
    if let Some(found) = of(&KNOWN.read().unwrap_or_else(|e| e.into_inner())) {
        return found;
    }
    let over = read(&format!("{file}.json")).and_then(|text| serde_json::from_str::<Overlay>(&text).ok()).unwrap_or_default();
    let mut words: Vec<(String, String)> = over.words.into_iter().collect();
    words.sort();
    let mut known = Known::new();
    for (at, words) in words {
        if let Some((_, english)) = at.split_once('/') {
            known.entry(english.to_string()).or_insert(words);
        }
    }
    let mut all = KNOWN.write().unwrap_or_else(|e| e.into_inner());
    if of(&all).is_none() {
        all.push((code, file.to_string(), known));
    }
    of(&all).flatten()
}

/// A Markdown data file in the person's language, section by section. One AI translated says so
/// under its title, and that the English original is the one that counts (2026-12-21): the Library
/// holds the privacy policy and the content rules. One nobody has translated says that instead, to
/// a reader of another language (2026-12-22).
pub fn markdown(file: &str, english: String) -> String {
    if language() == "en" {
        return english;
    }
    let Some(text) = read(file) else { return under_title(&english, crate::i18n::t("library.not_translated")) };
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
    under_title(laid, note)
}

/// A document with `note` as a quote under its title.
fn under_title(text: &str, note: &str) -> String {
    match text.split_once('\n') {
        Some((title, rest)) if title.starts_with("# ") => format!("{title}\n\n> {note}\n{rest}"),
        _ => format!("> {note}\n\n{text}"),
    }
}

/// The translated texts of the JSON data file `file`, each by its English (2027-01-01): for rows that a
/// server sends in English and that may be the file's own (the Donate page's steps and wishes), so a row
/// its owner never touched is still read in the person's language.
pub fn pairs(file: &str, english: &[u8]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Some(over) = read(file).and_then(|text| serde_json::from_str::<Overlay>(&text).ok()) else { return out };
    let Ok(mut value) = serde_json::from_slice::<serde_json::Value>(english) else { return out };
    walk(&mut String::new(), &mut value, &mut |at, text| {
        let Some(words) = over.words.get(at) else { return };
        if over.made_from.get(at).is_none_or(|made| *made == fingerprint(text)) {
            out.insert(text.clone(), words.clone());
        }
    });
    out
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

fn lay_table(over: &Overlay, file: &str, english: &str) -> String {
    let fields: std::collections::HashSet<&str> = over.words.keys().filter_map(|k| k.split_once('/')).map(|(field, _)| field).collect();
    let word = |field: &str, text: &str| if fields.contains(field) { over.words.get(&format!("{field}/{text}")).map(String::as_str) } else { None };
    if file.ends_with(".csv") { lay_csv(english, &word) } else { lay_ron(english, &word) }
}

/// A CSV text with each cell `word(column, cell)` knows replaced. Comment lines, blank ones and the
/// header stay as they are, as `data_parse::parse_csv` reads them.
fn lay_csv<'w>(text: &str, word: &dyn Fn(&str, &str) -> Option<&'w str>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut header: Option<Vec<String>> = None;
    let mut record = String::new();
    for line in text.split_inclusive('\n') {
        if record.is_empty() && (line.trim().is_empty() || line.trim_start_matches('\u{feff}').trim_start().starts_with('#')) {
            out.push_str(line);
            continue;
        }
        // A quoted cell may hold a line break: the record goes on until its quotes close.
        record.push_str(line);
        if record.matches('"').count() % 2 == 1 {
            continue;
        }
        let body = record.trim_end_matches(['\r', '\n']);
        let cells = csv_cells(body);
        match &header {
            None => {
                header = Some(cells.iter().map(|c| csv_words(c.trim_start_matches('\u{feff}'))).collect());
                out.push_str(body);
            }
            Some(columns) => {
                for (i, cell) in cells.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    match columns.get(i).and_then(|column| word(column, &csv_words(cell))) {
                        Some(said) => out.push_str(&format!("\"{}\"", said.replace('"', "\"\""))),
                        None => out.push_str(cell),
                    }
                }
            }
        }
        out.push_str(&record[body.len()..]);
        record.clear();
    }
    out.push_str(&record);
    out
}

/// A record cut at the commas that stand outside its quotes.
fn csv_cells(record: &str) -> Vec<&str> {
    let (mut cells, mut start, mut quoted) = (Vec::new(), 0, false);
    for (i, c) in record.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => {
                cells.push(&record[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    cells.push(&record[start..]);
    cells
}

/// What a cell says: without its quotes and the spaces around it.
fn csv_words(cell: &str) -> String {
    let cell = cell.trim();
    match cell.strip_prefix('"').and_then(|c| c.strip_suffix('"')) {
        Some(inside) => inside.replace("\"\"", "\"").trim().to_string(),
        None => cell.to_string(),
    }
}

/// A RON text with each string `word(field, string)` knows replaced, where the field is the last
/// name before a colon ("description" for each line of `description: ["...", "..."]`). A map's key
/// is never words, and a comment stays as it is.
fn lay_ron<'w>(text: &str, word: &dyn Fn(&str, &str) -> Option<&'w str>) -> String {
    let named = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out = String::with_capacity(text.len());
    let mut field = "";
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let next_is_colon = |after: &str| after.trim_start().starts_with(':');
        let mut taken = c.len_utf8();
        if rest.starts_with("//") {
            taken = rest.find('\n').unwrap_or(rest.len());
        } else if rest.starts_with("/*") {
            taken = rest.find("*/").map_or(rest.len(), |end| end + 2);
        } else if c == '"' {
            taken = ron_string(rest);
            let said = if next_is_colon(&rest[taken..]) { None } else { ron_words(&rest[..taken]).and_then(|s| word(field, &s)) };
            if let Some(said) = said {
                out.push_str(&format!("\"{}\"", said.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")));
                rest = &rest[taken..];
                continue;
            }
        } else if named(c) {
            taken = rest.find(|c: char| !named(c)).unwrap_or(rest.len());
            if next_is_colon(&rest[taken..]) {
                field = &rest[..taken];
            }
        }
        out.push_str(&rest[..taken]);
        rest = &rest[taken..];
    }
    out
}

/// How long the string at the start of `text` is, with its two quotes.
fn ron_string(text: &str) -> usize {
    let mut escaped = false;
    for (i, c) in text.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => return i + 1,
            _ => {}
        }
    }
    text.len()
}

/// What a RON string says, or None for one with an escape this does not know (left in English).
fn ron_words(quoted: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = quoted.strip_prefix('"')?.strip_suffix('"')?.chars();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => match chars.next()? {
                'n' => '\n',
                same @ ('"' | '\\' | '\'') => same,
                _ => return None,
            },
            c => c,
        });
    }
    Some(out)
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
        let tables = cases["tables"].as_array().expect("table cases");
        assert!(json.len() > 1 && markdown.len() > 1 && tables.len() > 1, "cases of every kind");
        for case in tables {
            let words = |k: &str| case[k].as_array().expect("lines").iter().map(|l| l.as_str().expect("a line")).collect::<Vec<_>>().join("\n");
            let over = serde_json::from_value(case["translated"].clone()).expect("a translated file");
            assert_eq!(lay_table(&over, case["file"].as_str().expect("a file"), &words("english")), words("shown"), "{}", case["why"]);
        }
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
        assert_eq!(under_title("# A\n\nB", "In English."), "# A\n\n> In English.\n\nB", "why a document shows in English");
    }

    #[test]
    fn english_is_left_as_it_is() {
        crate::i18n::set_language("en");
        assert!(matches!(json("glossary.json", b"{ \"terms\" : {} }"), Cow::Borrowed(_)));
        assert_eq!(markdown("library/x.md", "as\r\nit is".into()), "as\r\nit is");
    }
}
