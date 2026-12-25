//! The words a person reads, by key, for code both builds compile (2026-12-22).
//!
//! In the desktop app these are `i18n`'s own calls: the language the person chose. The simulation
//! and the ship's shape also compile into the server, which has no word lookup because it cannot know
//! a person's language: what it says to somebody stays English, read once from the same file the app
//! reads (data/i18n/en.json), or the key itself without that file. The tests, which run in the server
//! build too, read the same sentences in both. It was the simulation's own (crates/humanity-systems)
//! until the ship's sentences, the power checks and the storeys' names, were found in English.
//!
//! A sentence made here is a whole sentence with `{{name}}` placeholders, never glued from pieces,
//! and carries no `[[term]]` mark: the server's reader does not take marks out. A text that has them
//! (the ones pinned at the top of the chat's rooms) goes through [`plain`].

#[cfg(feature = "native")]
pub use crate::i18n::{list_and, t, tf, tn};

#[cfg(not(feature = "native"))]
pub use english::{list_and, t, tf, tn};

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

/// `t` for a key built at run time (`format!("{}.onset", illness.words)`).
pub fn t_dyn(key: &str) -> String {
    #[cfg(feature = "native")]
    let said = crate::i18n::t_dyn(key).to_string();
    #[cfg(not(feature = "native"))]
    let said = english::of(key).unwrap_or(key).to_string();
    said
}

/// The words of a key built at run time, or None where there is no such key: for an id a data file
/// writes, which may be one a mod added. Makes no String, so a page may ask it every frame.
pub fn known(key: &str) -> Option<&'static str> {
    #[cfg(feature = "native")]
    let said = crate::i18n::has(key).then(|| crate::i18n::t_dyn(key));
    #[cfg(not(feature = "native"))]
    let said = english::of(key);
    said
}

/// "A", "A or B", "A, B or C": the either-or of `list_and`.
pub fn list_or<S: AsRef<str>>(words: &[S]) -> String {
    match words {
        [] => String::new(),
        [one] => one.as_ref().to_string(),
        [rest @ .., last] => {
            let rest: Vec<&str> = rest.iter().map(AsRef::as_ref).collect();
            tf("common.list_or", &[("rest", &rest.join(t("common.list_separator"))), ("last", &last.as_ref())])
        }
    }
}

/// Short pieces on one line, "dusk.png, 2.7 MB", joined as the person's language joins them
/// (`common.clause_separator`): Chinese has its own comma, with no space after it. Empty pieces are
/// left out.
pub fn clauses(pieces: &[&str]) -> String {
    let said: Vec<&str> = pieces.iter().copied().filter(|p| !p.is_empty()).collect();
    said.join(t("common.clause_separator"))
}

/// Whole sentences one after the other (`common.two_sentences`): Chinese puts no space between them.
/// Empty ones are left out.
pub fn sentences(said: &[&str]) -> String {
    sentences_of(said)
}

/// `sentences` for a list built as it went.
pub fn sentences_of<S: AsRef<str>>(said: &[S]) -> String {
    let mut line = String::new();
    for s in said {
        add_sentence(&mut line, s.as_ref());
    }
    line
}

/// One more sentence at the end of `line`, as `sentences` puts it.
pub fn add_sentence(line: &mut String, more: &str) {
    if more.is_empty() {
        return;
    }
    *line = if line.is_empty() { more.to_string() } else { tf("common.two_sentences", &[("first", &*line), ("second", &more)]) };
}

/// Words with a smaller word beside them in brackets, "Kitchen (3)" (`common.aside`): Chinese has its
/// own brackets, with no space before them.
pub fn aside(words: impl std::fmt::Display, aside: impl std::fmt::Display) -> String {
    tf("common.aside", &[("words", &words), ("aside", &aside)])
}

/// A name and what it says, "Smelter: makes copper" (`common.label_value`): Chinese has its own colon,
/// with no space after it.
pub fn labelled(label: impl std::fmt::Display, value: impl std::fmt::Display) -> String {
    tf("common.label_value", &[("label", &label), ("value", &value)])
}

/// The label alone with its colon, "Smelter:", for a row that draws the value in a colour of its own.
pub fn label_alone(label: impl std::fmt::Display) -> String {
    labelled(label, "").trim_end().to_string()
}

/// The server's half: English from data/i18n/en.json, with the same calls the desktop has.
#[cfg(not(feature = "native"))]
mod english {
    use std::fmt::Display;

    /// The English for `key`, None when the file or the key is missing.
    pub(super) fn of(key: &str) -> Option<&'static str> {
        static ENGLISH: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
        let english: &'static serde_json::Value = ENGLISH.get_or_init(|| {
            std::fs::read_to_string(crate::storage::data_dir().join("i18n").join("en.json"))
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok())
                .unwrap_or(serde_json::Value::Null)
        });
        key.split('.').fold(english, |v, part| &v[part]).as_str()
    }

    fn fill(template: &str, vars: &[(&str, &dyn Display)]) -> String {
        vars.iter().fold(template.to_string(), |said, (name, value)| said.replace(&format!("{{{{{name}}}}}"), &value.to_string()))
    }

    pub fn t(key: &'static str) -> &'static str {
        of(key).unwrap_or(key)
    }

    pub fn tf(key: &'static str, vars: &[(&str, &dyn Display)]) -> String {
        fill(t(key), vars)
    }

    pub fn tn(key: &'static str, n: i64, vars: &[(&str, &dyn Display)]) -> String {
        let form = format!("{key}.{}", if n == 1 { "one" } else { "other" });
        let said = of(&form).map_or_else(|| form.clone(), |words| fill(words, vars));
        said.replace("{{n}}", &n.to_string())
    }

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
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same calls answer the same English in both builds: the app's lookup and the server's
    /// reader of the file.
    #[test]
    fn a_key_says_its_english_in_both_builds() {
        assert_eq!(t("quests.completed"), "Completed");
        assert_eq!(t_dyn("quests.completed"), "Completed");
        assert_eq!(tf("quests.step_count", &[("n", &2), ("total", &5)]), "Step 2 of 5");
        assert_eq!(tn("inventory.items_count", 1, &[]), "1 item");
        assert_eq!(tn("inventory.items_count", 14, &[]), "14 items");
        assert_eq!(list_and(&["A", "B", "C"]), "A, B and C");
        assert_eq!(list_or(&["A", "B", "C"]), "A, B or C");
        assert_eq!(clauses(&["dusk.png", "", "2.7 MB"]), "dusk.png, 2.7 MB");
        assert_eq!(sentences(&["It is on.", "", "It hums."]), "It is on. It hums.", "an empty one leaves no space behind");
        assert_eq!(aside("Kitchen", 3), "Kitchen (3)");
        assert_eq!(labelled("Smelter", "makes copper"), "Smelter: makes copper");
        assert_eq!((known("quests.completed"), known("no.such.key")), (Some("Completed"), None));
        assert_eq!(t("no.such.key"), "no.such.key", "a missing word shows its key, never nothing");
    }

    /// The glossary marks come out the same in both builds: the server pins the chat's texts without
    /// them, and the app knows such a text again by its words (relay/default_channels.rs `pinned_key`).
    #[test]
    fn glossary_marks_come_out_in_both_builds() {
        assert_eq!(plain("Linked [[relays|relay]] and a [[mod]]."), "Linked relays and a mod.");
        assert_eq!(plain("No marks, and an open [[ stays"), "No marks, and an open [[ stays");
    }
}
