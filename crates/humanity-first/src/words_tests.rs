//! Tests of the words compiled into this crate (words.rs, build.rs), against the language files themselves.

use super::*;

#[path = "../fingerprint.rs"]
mod fingerprint;

/// The `way_back` words of a language file, and what each says it was made from.
fn file(code: &str) -> (HashMap<String, String>, HashMap<String, String>) {
    let path = format!("{}/data/i18n/{code}.json", env!("HUMANITY_REPO_ROOT"));
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let of = |v: &serde_json::Value| serde_json::from_value(v["way_back"].clone()).unwrap_or_default();
    (of(&json), of(&json["made_from"]))
}

/// Every English word is there, and Chinese has each one whose English is still the one it was made from.
#[test]
fn the_words_are_the_files_own() {
    let (english, _) = file("en");
    assert!(english.len() > 10, "{english:?}");
    for (key, words) in &english {
        assert_eq!(all()["en"].get(&format!("way_back.{key}")), Some(words));
    }
    let (chinese, made_from) = file("zh");
    for (key, words) in &chinese {
        let current = fingerprint::of(&english[key]) == made_from[key];
        assert_eq!(all()["zh"].get(&format!("way_back.{key}")), current.then_some(words), "{key}");
    }
}

/// build.rs tells an outdated translation by the same fingerprint as the app and the website.
#[test]
fn the_fingerprint_is_the_one_everybody_uses() {
    let path = concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/i18n-fingerprint.json");
    let cases: HashMap<String, String> = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert!(!cases.is_empty());
    for (english, print) in &cases {
        assert_eq!(&fingerprint::of(english), print);
    }
}

/// A place is filled once, whatever stands in the value, and one nobody filled stays to be seen. The language is the
/// person's where it is known, else English. (One test: the language is the whole program's.)
#[test]
fn places_are_filled_and_the_language_is_theirs() {
    let said = tf("way_back.back", &[("before", &"{{before}} 0.1600.0")]);
    assert!(said.contains("{{before}} 0.1600.0"), "{said}");
    assert!(tf("way_back.back", &[]).contains("{{before}}"));
    set_language("zh");
    assert_eq!(t("way_back.title"), all()["zh"]["way_back.title"]);
    set_language("no-such-language");
    assert_eq!(t("way_back.title"), all()["en"]["way_back.title"]);
}
