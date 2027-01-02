//! Your earnings over one made-up list, the same the website is held to
//! (scripts/tests/earnings-web.test.js).

use super::*;

const SAVED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/earnings-v1.json"));

fn saved() -> (serde_json::Value, Vec<Entry>) {
    let saved: serde_json::Value = serde_json::from_str(SAVED).unwrap();
    let items: Vec<Entry> = serde_json::from_value(saved["items"].clone()).unwrap();
    (saved, items.into_iter().map(|e| e.clamped().unwrap()).collect())
}

#[test]
fn a_record_is_written_as_the_website_writes_it_and_read_back_whole() {
    let (saved, items) = saved();
    let written = serde_json::json!({ "v": 1, "items": [] }).to_string().replace("[]", &serde_json::to_string(&items).unwrap());
    let same: serde_json::Value = serde_json::from_str(&written).unwrap();
    assert_eq!(same, serde_json::from_str::<serde_json::Value>(saved["written"].as_str().unwrap()).unwrap());
    // The order of the fields too, entry by entry.
    for e in &items {
        assert!(saved["written"].as_str().unwrap().contains(&serde_json::to_string(e).unwrap()), "{}", e.who);
    }
    assert_eq!(serde_json::from_value::<Vec<Entry>>(same["items"].clone()).unwrap(), items);
}

#[test]
fn an_entry_counts_once_it_is_whole_and_says_what_it_lacks_until_then() {
    let (saved, items) = saved();
    let values: Vec<serde_json::Value> = items
        .iter()
        .map(|e| match e.cents("USD") {
            Ok(c) => serde_json::json!(c),
            Err(l) => serde_json::json!(l.as_str()),
        })
        .collect();
    assert_eq!(serde_json::json!(values), saved["values"]);
}

#[test]
fn a_year_is_summed_with_gifts_apart_and_the_services_cut_as_a_cost() {
    let (saved, items) = saved();
    assert_eq!(serde_json::json!(years(&items)), saved["years"]);
    for (year, want) in saved["sums"].as_object().unwrap() {
        assert_eq!(&serde_json::to_value(sums(&items, year, "USD")).unwrap(), want, "{year}");
    }
}

#[test]
fn the_newest_stand_first_and_those_without_a_day_before_them() {
    let (saved, items) = saved();
    for (year, want) in saved["order"].as_object().unwrap() {
        let got: Vec<&str> = of_year(&items, year).into_iter().map(|i| &items[i].id[..1]).collect();
        assert_eq!(&serde_json::json!(got), want, "{year}");
    }
}

/// The coins over two wallets and a year: the same list, worked out by hand, that the website is held to.
fn coins() -> (serde_json::Value, Vec<Entry>) {
    let all: serde_json::Value = serde_json::from_str(SAVED).unwrap();
    let items: Vec<Entry> = serde_json::from_value(all["coins"]["items"].clone()).unwrap();
    (all["coins"].clone(), items.into_iter().map(|e| e.clamped().unwrap()).collect())
}

#[test]
fn coins_that_leave_a_wallet_are_those_first_acquired_and_say_what_they_had_cost() {
    let (want, items) = coins();
    let values: Vec<serde_json::Value> = items.iter().map(|e| e.cents("USD").map_or_else(|l| serde_json::json!(l.as_str()), |c| serde_json::json!(c))).collect();
    assert_eq!(serde_json::json!(values), want["values"]);
    let got: std::collections::BTreeMap<String, Origin> = origins(&items, "USD").into_iter().map(|(i, o)| (i.to_string(), o)).collect();
    assert_eq!(serde_json::to_value(got).unwrap(), want["origins"]);
    for (year, sum) in want["sums"].as_object().unwrap() {
        assert_eq!(&serde_json::to_value(sums(&items, year, "USD")).unwrap(), sum, "{year}");
    }
}

#[test]
fn a_year_is_told_to_a_tax_adviser_in_the_same_tables_as_on_the_website() {
    let all: serde_json::Value = serde_json::from_str(SAVED).unwrap();
    // The keys stand in for their words, each with what fills its places.
    let say = |key: &str, vars: &[(&str, &str)]| vars.iter().fold(key.to_string(), |s, (k, v)| format!("{s}{{{k}={v}}}"));
    for (name, items) in [("coins", coins().1), ("items", saved().1)] {
        let got = tables::files(&items, "2027", "USD", &say);
        for (file, want) in got.iter().zip(all["files"][name].as_array().unwrap()) {
            assert_eq!((file.0.as_str(), file.1.as_str()), (want[0].as_str().unwrap(), want[1].as_str().unwrap()), "{name}");
        }
        assert_eq!(got.len(), all["files"][name].as_array().unwrap().len(), "{name}");
    }
}

#[test]
fn the_end_of_a_year_asks_once_what_was_left_unclaimed_where_coins_were_earned() {
    let (want, items) = coins();
    for (day, end) in want["year_end"].as_object().unwrap() {
        let got = year_end_open(&items, parse_date(day).unwrap(), "USD").map(|(day, unit)| serde_json::json!({ "day": day, "unit": unit }));
        assert_eq!(got.as_ref().unwrap_or(&serde_json::Value::Null), end, "{day}");
    }
}

#[test]
fn an_id_that_is_none_is_left_out_and_words_are_cut_to_their_length() {
    let whole = Entry { id: "a".repeat(32), who: "x".repeat(WHO_MAX + 9), why: "one\ntwo\u{7}".into(), zone: 99_999, ..Entry::default() };
    assert_eq!(Entry { id: "A".repeat(32), ..whole.clone() }.clamped(), None);
    assert_eq!(Entry { id: "a".repeat(31), ..whole.clone() }.clamped(), None);
    let kept = whole.clamped().unwrap();
    assert_eq!((kept.who.len(), kept.why.as_str(), kept.zone), (WHO_MAX, "one\ntwo", 1440));
}
