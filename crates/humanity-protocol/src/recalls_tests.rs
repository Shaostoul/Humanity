//! Recalls over four of the agency's own, and one made-up crowd. Seen red in the ways each test names.

use super::*;

const SAVED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/recalls-v1.json"));

fn saved() -> serde_json::Value {
    serde_json::from_str(SAVED).unwrap()
}

/// Red with the numbers left out of the barcodes, and with the oldest first.
#[test]
fn the_agencys_list_becomes_the_short_form() {
    let saved = saved();
    let told = Recalls::from_agency(saved["agency"].to_string().as_bytes(), "2027-01-01").unwrap();
    assert_eq!(serde_json::to_value(&told).unwrap(), saved["handed_on"]);
}

/// Red with the name of a product counted as its number, and with the dashes left in.
#[test]
fn a_number_finds_the_recalls_that_name_it_however_it_is_written() {
    let saved = saved();
    let list = List::from(serde_json::from_value::<Recalls>(saved["handed_on"].clone()).unwrap());
    for case in saved["asked"].as_array().unwrap() {
        let number = case["number"].as_str().unwrap();
        let links: Vec<&str> = list.naming(number).iter().map(|r| r.link.as_str()).collect();
        assert_eq!(serde_json::json!(links), case["finds"], "{number:?}");
    }
}

/// Red with the limit taken away (2024 found six recalls) and with the addresses not looked at.
#[test]
fn a_year_is_no_model_number_and_only_the_agencys_own_pages_are_handed_on() {
    let one = |i: usize, link: &str| {
        serde_json::json!({
            "RecallDate": "2026-01-02T00:00:00", "Title": format!("Lamp {i}"), "URL": link,
            "Description": format!("Sold in 2024 for $1,299. Models XB-10{i}/XB-20{i}, see www.example.com/7788{i}."),
        })
    };
    let mut agency: Vec<_> = (0..6).map(|i| one(i, &format!("https://www.cpsc.gov/Recalls/2026/{i}"))).collect();
    agency.push(one(7, "https://example.com/Recalls/2026/7"));
    agency.push(serde_json::json!({ "RecallDate": null, "Title": "No day", "URL": "https://www.cpsc.gov/8", "Description": "Model XB-999" }));
    let told = Recalls::from_agency(serde_json::to_string(&agency).unwrap().as_bytes(), "2026-01-03").unwrap();
    let numbers: Vec<Vec<&str>> = told.recalls.iter().map(|r| r.numbers.iter().map(String::as_str).collect()).collect();
    let want: Vec<Vec<String>> = (0..6).map(|i| vec![format!("XB10{i}"), format!("XB10{i}XB20{i}"), format!("XB20{i}")]).collect();
    assert_eq!(numbers, want);
}

#[test]
fn what_is_no_list_is_refused() {
    assert!(Recalls::from_agency(b"<html>busy</html>", "2026-01-03").is_err());
    assert!(Recalls::from_agency(br#"{"error":"busy"}"#, "2026-01-03").is_err());
}
