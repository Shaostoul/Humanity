//! The words a person reads, by key, for code both builds compile (2026-12-22).
//!
//! In the desktop app these are `humanity_core::i18n`'s own calls: the language the person chose.
//! This crate also compiles into the server, which has no word lookup because it cannot know a
//! person's language: what it says to somebody stays English, read once from the same file the app
//! reads (data/i18n/en.json), or the key itself without that file. The simulation's tests, which run
//! in the server build too, read the same sentences in both. Until this file, `crafting::home_store`
//! and `illness` each had their own reader of that file, and everything else was English in the code.
//!
//! A sentence made here is a whole sentence with `{{name}}` placeholders, never glued from pieces,
//! and carries no `[[term]]` mark: the server's reader does not take marks out.

#[cfg(feature = "native")]
pub use humanity_core::i18n::{list_and, t, tf, tn};

#[cfg(not(feature = "native"))]
pub use english::{list_and, t, tf, tn};

/// `t` for a key built at run time (`format!("{}.onset", illness.words)`).
pub fn t_dyn(key: &str) -> String {
    #[cfg(feature = "native")]
    let said = humanity_core::i18n::t_dyn(key).to_string();
    #[cfg(not(feature = "native"))]
    let said = english::of(key).unwrap_or(key).to_string();
    said
}

/// What a notice calls a machine or a garden bed it knows only by its id. English makes words of the
/// id ("grow_bed_2" is "grow bed 2"). Another language takes the machine's own name from the catalog,
/// which holds it in that language, and keeps the number; an id no shipped home or catalog knows
/// stays the id's words.
pub fn placed(id: &str) -> String {
    let plain = id.replace('_', " ");
    if humanity_core::data_words::language() == "en" {
        return plain;
    }
    static NAMES: humanity_core::data_words::PerLanguage<std::collections::HashMap<String, String>> = humanity_core::data_words::PerLanguage::new();
    let names = NAMES.get(|| {
        let dir = humanity_core::storage::data_dir().join("machines");
        let labels: std::collections::HashMap<String, String> = humanity_ship::machines::catalog::MachineCatalog::load(Some(&dir))
            .defs()
            .into_iter()
            .filter(|(_, d)| !d.label.is_empty())
            .map(|(kind, d)| (kind, d.label))
            .collect();
        // The shipped homes give some machines short ids ("courtbed_3" is a grow bed).
        let mut named = labels.clone();
        for file in ["home.ron", "home_solo.ron", "home_cell.ron", "ship.ron"] {
            let Some(home) = humanity_ship::machines::MachineHome::load_file(&dir.join(file)) else { continue };
            for m in &home.instances {
                let stem = m.id.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
                if let Some(label) = labels.get(&m.machine) {
                    named.entry(stem.to_string()).or_insert_with(|| label.clone());
                }
            }
        }
        named
    });
    let stem = id.trim_end_matches(|c: char| c.is_ascii_digit());
    let number = &id[stem.len()..];
    let stem = stem.trim_end_matches('_');
    match names.get(stem).or_else(|| names.get(&format!("aeroponic_tower_{stem}"))) {
        Some(name) if number.is_empty() => name.clone(),
        Some(name) => format!("{name} {number}"),
        None => plain,
    }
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

/// The server's half: English from data/i18n/en.json, with the same calls the desktop has.
#[cfg(not(feature = "native"))]
mod english {
    use std::fmt::Display;

    /// The English for `key`, None when the file or the key is missing.
    pub(super) fn of(key: &str) -> Option<&'static str> {
        static ENGLISH: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
        let english: &'static serde_json::Value = ENGLISH.get_or_init(|| {
            std::fs::read_to_string(humanity_core::storage::data_dir().join("i18n").join("en.json"))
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
        assert_eq!(t("no.such.key"), "no.such.key", "a missing word shows its key, never nothing");
    }

    /// A notice names a garden bed in the person's language, and English keeps the id's words.
    #[cfg(feature = "native")]
    #[test]
    fn a_bed_is_named_in_the_persons_language() {
        assert_eq!(placed("grow_bed_2"), "grow bed 2");
        assert!(humanity_core::i18n::set_language("zh"));
        let said = [placed("grow_bed_2"), placed("courtbed_3"), placed("grow_bed"), placed("no_such_thing_4")];
        humanity_core::i18n::set_language("en");
        let latin = |s: &str| s.chars().any(|c| c.is_ascii_alphabetic());
        assert!(!latin(&said[0]) && said[0].ends_with(" 2"), "{said:?}");
        assert_eq!(said[1], format!("{} 3", said[2]), "a shipped home's short id takes its machine's name: {said:?}");
        assert_eq!(said[3], "no such thing 4", "an id nothing knows keeps its words: {said:?}");
    }
}
