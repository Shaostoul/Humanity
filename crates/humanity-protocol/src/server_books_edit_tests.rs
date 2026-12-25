//! The editor's rules (server_books_edit.rs) walked through the shared steps
//! (scripts/tests/fixtures/server-books-edit-v1.json), the ones the website's half walks in
//! scripts/tests/server-books-web.test.js. The numbers and names are invented.

use super::*;
use crate::server_books::refusal_after;
use serde_json::Value;

fn fixture(name: &str) -> Value {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures").join(name);
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// A line nobody has seen changes and goes freely; a published one is only ever marked, its facts as
/// they were; and whatever the owner presses, what they hold afterwards is what a server takes.
///
/// `lines` is what must be true of the lines a step names (null: the line is gone, or the field is left
/// out); `payload_blake3` is the whole of the books, so nothing else moved either.
#[test]
fn every_step_of_the_editor_ends_as_the_website_ends_it() {
    let sample = fixture("server-books-v1.json");
    let day = |k: &str| parse_date(sample[k].as_str().unwrap()).unwrap();
    let (today, was_day) = (day("today"), day("was_day"));
    let published: Books = serde_json::from_value(sample["books"].clone()).unwrap();
    let steps = fixture("server-books-edit-v1.json");
    let steps = steps["steps"].as_array().unwrap();
    assert!(steps.len() > 25);
    let mut b = published.clone();
    for s in steps {
        let why = s["why"].as_str().unwrap();
        let edit: Edit = serde_json::from_value(s["edit"].clone()).unwrap_or_else(|e| panic!("{why}: {e}"));
        let after = match apply(&b, &published, &edit, s["new_id"].as_str().unwrap(), today) {
            Ok(after) => after,
            Err(p) => {
                let r = &s["refusal"];
                assert_eq!((Some(p.code), Some(p.list.as_str()), Some(p.id.as_str())), (r["code"].as_str(), r["list"].as_str(), r["id"].as_str()), "{why}");
                continue;
            }
        };
        assert!(s.get("refusal").is_none(), "{why}: it is refused");
        let written = serde_json::to_value(&after).unwrap();
        for (list, ids) in s["lines"].as_object().unwrap() {
            for (id, want) in ids.as_object().unwrap() {
                let got = written[list].as_array().unwrap().iter().find(|l| l["id"] == **id);
                assert_eq!(got.is_none(), want.is_null(), "{why}: {id}");
                for (field, v) in want.as_object().into_iter().flatten() {
                    assert_eq!(got.unwrap().get(field).unwrap_or(&Value::Null), v, "{why}: {id}.{field}");
                }
            }
        }
        assert_eq!(blake3::hash(&encode(&after).unwrap()).to_hex().as_str(), s["payload_blake3"].as_str().unwrap(), "{why}: the whole of the books");
        assert_eq!(refusal_after(&published, was_day, &after, today), None, "{why}: the server takes it");
        b = after;
    }
}

/// Every line right and no list over its limit, and still more than one version holds: said while it is
/// being written, not when it is published.
#[test]
fn books_too_big_to_publish_are_refused_at_the_press() {
    let sample = fixture("server-books-v1.json");
    let today = parse_date(sample["today"].as_str().unwrap()).unwrap();
    let mut b: Books = serde_json::from_value(sample["books"].clone()).unwrap();
    let line = Entry { note: "x".repeat(200), ..b.entries[5].clone() };
    b.entries.extend((0..1_200).map(|n| Entry { id: format!("x{n}"), ..line.clone() }));
    let press = Edit::MoveBook { id: b.books[0].id.clone(), up: false };
    assert_eq!(apply(&b, &Books::default(), &press, "", today).unwrap_err().code, "too_big");
}
