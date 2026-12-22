//! names.rs on the cases both apps share, and the two things only this side can check: the words
//! each language uses for the app and the server are reserved, and the website's list of lookalike
//! letters is the one the crate's table gives.

use super::*;
use serde_json::Value;
use std::collections::BTreeMap;

fn repo(path: &str) -> String {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())).replace("\r\n", "\n")
}

fn cases(part: &str) -> Vec<Vec<Value>> {
    let all: Value = serde_json::from_str(&repo("scripts/tests/fixtures/names-v1.json")).expect("the cases are JSON");
    all[part].as_array().expect(part).iter().map(|c| c.as_array().expect("a case is a list").clone()).collect()
}

fn text(v: &Value) -> &str {
    v.as_str().expect("words")
}

/// Every case at once, so one run shows all that differ.
fn all_as(part: &str, answer: impl Fn(&[Value]) -> Value) {
    let wrong: Vec<String> = cases(part)
        .iter()
        .filter_map(|c| {
            let (asked, want) = c.split_at(c.len() - 1);
            let got = answer(asked);
            (got != want[0]).then(|| format!("{asked:?}: {got} and not {}", want[0]))
        })
        .collect();
    assert!(wrong.is_empty(), "{part}: {} wrong\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_typed_name_is_tidied_as_the_shared_cases_say() {
    all_as("tidy", |c| tidy(text(&c[0])).into());
    for c in cases("tidy") {
        let once = tidy(text(&c[0]));
        assert_eq!(tidy(&once), once, "tidying a tidy name changes nothing");
    }
}

#[test]
fn a_name_is_checked_as_the_shared_cases_say() {
    all_as("check", |c| check(text(&c[0])).err().map_or("", Refusal::word).into());
}

#[test]
fn the_same_name_in_other_capitals_is_the_same_name() {
    all_as("same", |c| same(text(&c[0]), text(&c[1])).into());
}

#[test]
fn names_nobody_could_tell_apart_are_alike() {
    all_as("alike", |c| alike(text(&c[0]), text(&c[1])).into());
}

#[test]
fn a_text_calls_on_the_people_the_shared_cases_say() {
    all_as("mentions", |c| {
        let known: Vec<String> = c[1].as_array().unwrap().iter().map(|n| folded(text(n))).collect();
        let line = text(&c[0]);
        let found = mentions(line, |n| known.iter().any(|k| k == n));
        for (at, name) in &found {
            assert_eq!(&line[at.clone()], format!("@{name}"), "the place is the @ and the name");
        }
        found.iter().map(|(_, name)| Value::from(*name)).collect()
    });
}

/// Two names that are the same share their second look, so one question to a server's list finds
/// either, and a name is always alike itself.
#[test]
fn the_same_name_always_shares_a_look() {
    for c in cases("same").iter().filter(|c| c[2] == Value::Bool(true)) {
        assert_eq!(looks(text(&c[0]))[1], looks(text(&c[1]))[1], "{c:?}");
    }
}

/// A person who reads the app in Chinese sees 系统 and 服务器 where another sees System and Server,
/// so those words are nobody's name either.
#[test]
fn what_each_language_calls_the_app_and_the_server_is_nobodys() {
    let mut read = 0;
    for file in std::fs::read_dir(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/i18n")).unwrap().flatten() {
        let name = file.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".json") {
            continue;
        }
        let words: Value = serde_json::from_str(&repo(&format!("data/i18n/{name}"))).unwrap_or_else(|e| panic!("{name}: {e}"));
        for key in ["/chat/from_server_sender", "/diagnostics/system", "/diagnostics/server"] {
            let word = words.pointer(key).and_then(|w| w.as_str().or_else(|| w.get("text").and_then(Value::as_str)));
            if let Some(word) = word {
                read += 1;
                assert!(reserved(&tidy(word)), "{name} {key}: \"{word}\" must be in names::RESERVED (and in web/shared/names.js)");
            }
        }
    }
    assert!(read >= 6, "English and Chinese at least say all three: read {read}");
}

/// THE WEBSITE'S LOOKALIKES ARE THE CRATE'S. A browser knows every letter's alphabet but not which
/// letters look alike, so web/shared/names.js carries the letters that can imitate a reserved name.
/// `HUMANITY_WRITE_NAME_LOOKS=1` writes them again when this fails.
#[test]
fn the_websites_lookalikes_are_these() {
    let wanted: HashSet<char> = RESERVED.iter().flat_map(|r| reserved_key(r).chars().collect::<Vec<_>>()).chain(['r', 'n']).collect();
    let mut by_look: BTreeMap<String, String> = BTreeMap::new();
    for c in ('\u{80}'..=char::MAX).filter(|c| is_part(*c) && !is_mark(*c) && settled(&c.to_string()) == c.to_string()) {
        let look: String = c.to_string().nfd().flat_map(reserved_letter).collect();
        // What the browser works out by itself: the letter without its accents, in small.
        let plain: String = c.to_string().nfd().filter(|c| !unicode_normalization::char::is_combining_mark(*c)).flat_map(char::to_lowercase).collect();
        if look != plain && !look.is_empty() && look.chars().all(|l| wanted.contains(&l)) {
            by_look.entry(look).or_default().push(c);
        }
    }
    let line = format!("  const LOOKALIKES = {};", serde_json::to_string(&by_look).unwrap());
    let path = "web/shared/names.js";
    let have = repo(path);
    let old = have.lines().find(|l| l.starts_with("  const LOOKALIKES = ")).expect("web/shared/names.js holds its lookalikes on one line");
    if old != line && std::env::var("HUMANITY_WRITE_NAME_LOOKS").as_deref() == Ok("1") {
        std::fs::write(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(path), have.replace(old, &line)).unwrap();
        return;
    }
    assert!(old == line, "web/shared/names.js holds another list of lookalikes; write it again with HUMANITY_WRITE_NAME_LOOKS=1");
}
