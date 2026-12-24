//! THE WORDS THIS CRATE SAYS, by key as everywhere (`way_back.*` in data/i18n/). They are compiled in, because the
//! small program must be able to speak when the data folder is gone too, and they are cut out of the language files as
//! it is built (build.rs): all the app's words are 4 MB, which every update would carry a second time.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::{Mutex, OnceLock};

/// Each language's words by key, without the ones whose English has changed since they were translated.
type Words = HashMap<String, HashMap<String, String>>;

fn all() -> &'static Words {
    static WORDS: OnceLock<Words> = OnceLock::new();
    WORDS.get_or_init(|| serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/words.json"))).unwrap_or_default())
}

static LANGUAGE: Mutex<Option<&'static str>> = Mutex::new(None);

/// Speak `code` from now on; one that is not there stays English.
pub fn set_language(code: &str) {
    let known = all().get_key_value(code).map(|(code, _)| code.as_str());
    *LANGUAGE.lock().unwrap_or_else(|e| e.into_inner()) = known;
}

/// The words of `key`: the person's language, else English, else the key.
pub fn t(key: &'static str) -> &'static str {
    let language = *LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
    let said = |code: &str| all().get(code)?.get(key).map(String::as_str);
    language.and_then(said).or_else(|| said("en")).unwrap_or(key)
}

/// `t` with its `{{name}}` places filled, each once, so a value that looks like a place stays as it is.
pub fn tf(key: &'static str, vars: &[(&str, &dyn Display)]) -> String {
    let (mut said, mut rest) = (String::new(), t(key));
    while let Some((before, (name, after))) = rest.split_once("{{").and_then(|(before, more)| Some((before, more.split_once("}}")?))) {
        said.push_str(before);
        match vars.iter().find(|(n, _)| *n == name) {
            Some((_, value)) => said.push_str(&value.to_string()),
            None => said.push_str(&format!("{{{{{name}}}}}")),
        }
        rest = after;
    }
    said + rest
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
