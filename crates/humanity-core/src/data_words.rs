//! A data file's words in the person's language, for the loaders that read a file their own way
//! (2026-12-22, docs/design/words-i18n.md section 10, "The game's own things").
//!
//! Most data files come through `embedded_data::load_data_or_embedded`, which lays a translation over
//! them by itself. A loader that reads a file by hand calls [`text`] on what it read, before it parses
//! it, and one that keeps what it made for the whole run keeps it in a [`PerLanguage`], so choosing
//! another language shows it at once. Both compile into the server too, which speaks English: it
//! cannot know a person's language, and each app shows its person their own.

use std::sync::RwLock;

/// The language in use: the person's in the app, English on the server.
pub fn language() -> &'static str {
    #[cfg(feature = "native")]
    let code = crate::i18n::language();
    #[cfg(not(feature = "native"))]
    let code = "en";
    code
}

/// `english`, the text of `data/<file>` (forward slashes), with its words in the person's language
/// where that file is translated.
pub fn text(file: &str, english: impl Into<String>) -> String {
    let english = english.into();
    #[cfg(feature = "native")]
    if let std::borrow::Cow::Owned(laid) = crate::i18n_texts::data(file, english.as_bytes()) {
        return String::from_utf8(laid).unwrap_or(english);
    }
    #[cfg(not(feature = "native"))]
    let _ = file;
    english
}

/// `english`, a string that is in one of `files` (CSV or RON, under data/) but reached the app
/// some other way, in the person's language where one of them is translated (2026-12-22): what a
/// server's answer carries, which is always English, or a home's own file, which the app keeps in
/// English because it writes it back. Anything else, a person's own words included, stays as it is.
pub fn said(files: &[&str], english: &str) -> String {
    #[cfg(feature = "native")]
    if let Some(words) = files.iter().find_map(|file| crate::i18n_texts::said(file, english)) {
        return words;
    }
    #[cfg(not(feature = "native"))]
    let _ = files;
    english.to_string()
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

#[cfg(all(test, feature = "native"))]
mod tests {
    use super::*;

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

    /// An item's name and its Chinese, whichever the shipped file holds: a test that wrote one down
    /// ("Iron Ingot") failed when that item was replaced.
    fn a_translated_name() -> (String, String) {
        let at = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/i18n/zh/items.csv.json");
        let file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(at).expect("the Chinese items")).expect("JSON");
        let plain = |s: &str| s.contains(' ') && s.chars().all(|c| c.is_ascii_alphabetic() || c == ' ');
        file["words"].as_object().expect("words").iter()
            .filter_map(|(k, v)| Some((k.strip_prefix("name/")?, v.as_str()?)))
            .find(|(en, zh)| plain(en) && !zh.is_ascii())
            .map(|(en, zh)| (en.to_string(), zh.to_string()))
            .expect("an item with a Chinese name")
    }

    /// A file read by hand has its words in the person's language, and in English it is untouched.
    #[test]
    fn a_file_read_by_hand_speaks_the_language() {
        let (en, zh) = a_translated_name();
        let file = &format!("id,name,description\nthing,{en},x\n");
        assert_eq!(&text("items.csv", file), file);
        assert!(crate::i18n::set_language("zh"));
        let laid = text("items.csv", file);
        crate::i18n::set_language("en");
        assert!(laid.contains(&format!("thing,\"{zh}\",x")), "{laid}");
    }

    /// A string a server sent, or a home's file kept in English, is said in the person's language
    /// from the file that holds it; what no file holds, a person's own words included, stays as it is.
    #[test]
    fn a_string_that_came_another_way_is_said_too() {
        let (en, zh) = a_translated_name();
        assert_eq!(said(&["items.csv"], &en), en);
        assert!(crate::i18n::set_language("zh"));
        let answers = [
            said(&["items.csv"], &en),
            said(&["recipes.csv", "items.csv"], &en),
            said(&["items.csv"], "My own ingot"),
            said(&["no_such_file.ron"], &en),
        ];
        crate::i18n::set_language("en");
        assert_eq!(answers[0], zh);
        assert_ne!(answers[1], en, "a later file is asked too: {answers:?}");
        assert_eq!(answers[2], "My own ingot");
        assert_eq!(answers[3], en);
    }
}
