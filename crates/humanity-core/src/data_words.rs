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

    /// A file read by hand has its words in the person's language, and in English it is untouched.
    #[test]
    fn a_file_read_by_hand_speaks_the_language() {
        let file = "id,name,description\niron_ingot,Iron Ingot,x\n";
        assert_eq!(text("items.csv", file), file);
        assert!(crate::i18n::set_language("zh"));
        let laid = text("items.csv", file);
        crate::i18n::set_language("en");
        assert!(laid.contains("iron_ingot,\"铁锭\",x"), "{laid}");
    }
}
