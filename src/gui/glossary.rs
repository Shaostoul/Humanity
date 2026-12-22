//! In-app glossary / dictionary (v0.195.0).
//!
//! Loads `data/glossary.json` at app init and exposes a lookup table for
//! definitions of HumanityOS-specific and general technical terms (Ed25519,
//! Dilithium3, federation, peer-to-peer, etc.). Operator 2026-05-08:
//! "we need to assume that anyone using the app has never used an app or
//! played a video game before. They'll have no idea what ed25519 or
//! dilithium3 or tcp/ip ... means. If there's a word on the screen ...
//! they should be able to mouse over it and hold the alt key ... and get
//! the definition of that word as it is in HumanityOS' dictionary."
//!
//! Lookup is case-insensitive. Use `widgets::definition_text` to render a
//! label that shows the definition on Alt+hover. As of v0.195.0 only the
//! foundation is wired — incremental adoption across pages follows.

use std::collections::HashMap;

use humanity_core::data_words::PerLanguage;

/// One glossary entry. Mirrors the shape of `data/glossary.json::terms[*]`.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct GlossaryEntry {
    pub term: String,
    #[serde(default)]
    pub category: String,
    pub definition: String,
    /// Optional external reference. `null` in the JSON must behave like
    /// absent (v0.989.1: five authored `"link": null` entries poisoned the
    /// whole parse, and the loader's degrade-to-empty design turned that
    /// into a silently BLANK dictionary since the entries landed - the new
    /// shipped-data test caught it).
    #[serde(default, deserialize_with = "null_as_empty")]
    pub link: String,
}

/// Deserialize a string field treating JSON `null` as "".
fn null_as_empty<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde::Deserialize;
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}

/// Top-level shape of glossary.json.
#[derive(Debug, Clone, serde::Deserialize)]
struct GlossaryFile {
    #[serde(default)]
    categories: HashMap<String, String>,
    terms: HashMap<String, GlossaryEntry>,
}

/// Lazily-loaded global glossary. First call to `lookup` parses the JSON
/// from `data/glossary.json` and caches the result, one for each language
/// asked for. Subsequent calls hit the cache.
static GLOSSARY: PerLanguage<Glossary> = PerLanguage::new();

pub struct Glossary {
    /// Lowercased term key → entry. Lookup is case-insensitive so
    /// "Ed25519", "ed25519", and "ED25519" all resolve.
    terms: HashMap<String, GlossaryEntry>,
    /// Category id → human-readable display name.
    #[allow(dead_code)]
    categories: HashMap<String, String>,
    /// The terms' names in a language written without spaces (杠杆), each with its key, so text in
    /// that language finds its terms too (`named_without_spaces`). Empty in English.
    named: HashMap<char, Vec<(String, String)>>,
}

/// The names `Glossary::cut` looks for, by their first character, the longest first: a term's Chinese
/// or Japanese name, without the letters in brackets after it (天文单位（AU）). Left out: a name of one
/// character, which other words are full of (铁 iron, 铁路 railway), and a term with words in brackets
/// saying which of its senses is meant (系统（ECS） is "system (ecs)", 生成（在世界里出现）), since the bare word
/// usually means the everyday one.
fn named_without_spaces(terms: &HashMap<String, GlossaryEntry>) -> HashMap<char, Vec<(String, String)>> {
    let mut keys: Vec<&String> = terms.keys().filter(|k| !k.contains('(')).collect();
    // Two terms with one name: the first by key, the same on every start.
    keys.sort();
    let mut named: HashMap<char, Vec<(String, String)>> = HashMap::new();
    for key in keys {
        let (name, brackets) = terms[key].term.split_once('（').unwrap_or((&terms[key].term, ""));
        let name = name.trim();
        if name.chars().count() < 2 || !name.contains(humanity_core::text::unspaced) || brackets.contains(humanity_core::text::unspaced) {
            continue;
        }
        let Some(first) = name.chars().next() else { continue };
        named.entry(first).or_default().push((name.to_string(), key.clone()));
    }
    for names in named.values_mut() {
        names.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    }
    named
}

impl Glossary {
    /// Look up a term, case-insensitive. Returns None if the term isn't
    /// in the dictionary — caller should fall back to "no definition
    /// available" or just render plain text.
    pub fn lookup(&self, term: &str) -> Option<&GlossaryEntry> {
        self.terms.get(&term.to_lowercase()).or_else(|| {
            let name = term.trim();
            let (_, key) = self.named.get(&name.chars().next()?)?.iter().find(|(n, _)| n == name)?;
            self.terms.get(key)
        })
    }

    /// `text` cut into pieces, true for each that is a term's name in a language written without
    /// spaces, the longest name at each place. The pieces joined are `text` again.
    pub fn cut<'a>(&self, text: &'a str) -> Vec<(&'a str, bool)> {
        let mut out = Vec::new();
        // What is not in `out` yet, and how far into it no term begins.
        let (mut rest, mut read) = (text, 0);
        loop {
            let (before, ahead) = rest.split_at(read);
            let Some(c) = ahead.chars().next() else { break };
            match self.named.get(&c).and_then(|names| names.iter().find(|(name, _)| ahead.starts_with(name.as_str()))) {
                Some((name, _)) => {
                    let (term, after) = ahead.split_at(name.len());
                    if !before.is_empty() {
                        out.push((before, false));
                    }
                    out.push((term, true));
                    (rest, read) = (after, 0);
                }
                None => read += c.len_utf8(),
            }
        }
        if !rest.is_empty() {
            out.push((rest, false));
        }
        out
    }

    /// Look up a single word as clicked in running text (v0.989, the
    /// Library define mode): trims surrounding punctuation and tries the
    /// bare word. Multi-word terms ("semi-major axis") stay reachable via
    /// the Dictionary search; a single click can only carry one word.
    pub fn lookup_word(&self, raw: &str) -> Option<&GlossaryEntry> {
        let w = raw.trim_matches(|c: char| !c.is_alphanumeric());
        if w.is_empty() {
            return None;
        }
        self.lookup(w)
    }

    /// Total term count — useful for diagnostics / Settings page status.
    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.terms.len()
    }

    /// Every entry, sorted by display term - the Dictionary browser's
    /// backing list (v0.989).
    pub fn entries_sorted(&self) -> Vec<&GlossaryEntry> {
        let mut v: Vec<&GlossaryEntry> = self.terms.values().collect();
        v.sort_by(|a, b| a.term.to_lowercase().cmp(&b.term.to_lowercase()));
        v
    }

    /// Category id -> human display name ("space" -> "Space & Astronomy").
    pub fn category_name(&self, id: &str) -> Option<&str> {
        self.categories.get(id).map(|s| s.as_str())
    }

    /// Category ids in display-name order, for the filter chips.
    pub fn category_ids(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.categories.keys().map(|s| s.as_str()).collect();
        v.sort_by_key(|id| self.categories.get(*id).cloned().unwrap_or_default());
        v
    }
}

/// Load + cache the global glossary. Called once during app init.
/// Subsequent calls are cheap. If the file is missing or malformed,
/// installs an empty glossary so lookups return None silently —
/// definition tooltips just don't appear, app still works.
pub fn install() -> &'static Glossary {
    GLOSSARY.get(|| {
        // Disk first (hot-editable, mods can extend it), but ALWAYS fall
        // back to the compile-time embedded copy - an install whose data
        // dir lacks glossary.json used to get a silently EMPTY Dictionary
        // page (operator 2026-07-28: "the glossary appears to have no
        // words in it"; the exe carried all 201 terms the whole time).
        let path = humanity_core::storage::data_dir().join("glossary.json");
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                humanity_core::embedded_data::note_builtin_copy(
                    "glossary.json",
                    format_args!("{} could not be read ({e})", path.display()),
                );
                humanity_core::embedded_data::GLOSSARY_JSON.as_bytes().to_vec()
            }
        };
        // In the person's language where it is translated.
        let read = |bytes: &[u8]| serde_json::from_slice::<GlossaryFile>(&humanity_core::i18n_texts::json("glossary.json", bytes));
        let parsed: GlossaryFile = match read(&bytes) {
            Ok(g) => g,
            Err(e) => {
                humanity_core::embedded_data::note_builtin_copy("glossary.json", format_args!("{} does not parse ({e})", path.display()));
                match read(humanity_core::embedded_data::GLOSSARY_JSON.as_bytes()) {
                    Ok(g) => g,
                    Err(e2) => {
                        log::warn!("Embedded glossary also failed ({e2}); dictionary blank.");
                        return Glossary { terms: HashMap::new(), categories: HashMap::new(), named: HashMap::new() };
                    }
                }
            }
        };
        // Normalize keys to lowercase so lookup is case-insensitive
        // regardless of how the JSON was authored.
        let terms: HashMap<String, GlossaryEntry> = parsed.terms
            .into_iter()
            .map(|(k, v)| (k.to_lowercase(), v))
            .collect();
        log::info!("Glossary loaded: {} terms across {} categories.", terms.len(), parsed.categories.len());
        let named = named_without_spaces(&terms);
        Glossary { terms, categories: parsed.categories, named }
    })
}

/// Get the cached glossary, initializing if needed.
pub fn glossary() -> &'static Glossary {
    install()
}

#[cfg(test)]
mod tests {
    /// The shipped glossary must parse and carry its full term set - the
    /// runtime loader degrades to an EMPTY dictionary on any parse error
    /// (by design, so the app never dies over a bad JSON edit), which means
    /// only this test stands between a malformed edit and a silently blank
    /// Dictionary page (v0.989).
    #[test]
    fn shipped_glossary_parses_with_terms() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/glossary.json");
        let bytes = std::fs::read(&path).expect("data/glossary.json readable");
        let parsed: super::GlossaryFile =
            serde_json::from_slice(&bytes).expect("glossary.json parses");
        assert!(parsed.terms.len() >= 150, "term count {}", parsed.terms.len());
        assert!(!parsed.categories.is_empty(), "categories present");
        // Every term's category id must exist in the categories map, so the
        // Dictionary's filter chips cover every card.
        for (k, e) in &parsed.terms {
            assert!(
                parsed.categories.contains_key(&e.category),
                "term {k} names unknown category {}",
                e.category
            );
        }
    }

    /// Chinese text is cut at its terms, longest name first, and a cut-out name is looked up like an
    /// English word; English text comes back whole.
    #[test]
    fn terms_are_found_in_text_written_without_spaces() {
        let entry = |term: &str| super::GlossaryEntry { term: term.into(), category: String::new(), definition: String::new(), link: String::new() };
        let terms: std::collections::HashMap<_, _> = [("lever", "杠杆"), ("lever arm", "杠杆臂"), ("au", "天文单位（AU）"), ("iron", "铁"), ("system (ecs)", "系统（ECS）"), ("spawn", "抬起（在世界里出现）"), ("relay", "relay")]
            .map(|(k, t)| (k.to_string(), entry(t)))
            .into();
        let named = super::named_without_spaces(&terms);
        let g = super::Glossary { terms, categories: Default::default(), named };
        assert_eq!(g.cut("用杠杆臂抬起铁路系统，再用杠杆。"), [("用", false), ("杠杆臂", true), ("抬起铁路系统，再用", false), ("杠杆", true), ("。", false)]);
        assert_eq!(g.cut("一天文单位"), [("一", false), ("天文单位", true)], "without what stands in brackets");
        assert_eq!(g.cut("a relay and a lever"), [("a relay and a lever", false)]);
        assert_eq!(g.lookup("杠杆臂").map(|e| e.term.as_str()), Some("杠杆臂"));
        assert_eq!(g.lookup("Relay").map(|e| e.term.as_str()), Some("relay"));
        assert!(g.lookup("铁路").is_none());
    }

    /// The embedded fallback (v0.1030) must itself parse with the full
    /// term set - it is the last line between a data-dir-less install and
    /// a blank Dictionary, so it gets the same bar as the disk file.
    #[test]
    fn embedded_glossary_parses_with_terms() {
        let parsed: super::GlossaryFile =
            serde_json::from_str(humanity_core::embedded_data::GLOSSARY_JSON)
                .expect("embedded GLOSSARY_JSON parses");
        assert!(parsed.terms.len() >= 150, "term count {}", parsed.terms.len());
    }
}
