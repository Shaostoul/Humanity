// Strict JSON (BUG-517, 2026-12-13): the rule both apps read a signed JSON text they hold whole by,
// held to the shared fixture scripts/tests/fixtures/strict-json-v1.json, which
// scripts/tests/strict-json-web.test.js holds web/shared/strict-json.js to.

use super::*;

const FIXTURE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/strict-json-v1.json"));

/// THE SHARED FIXTURE: every accepted text reads as exactly its value, and every refused one is
/// refused, the same answers the website's reader gives.
#[test]
fn strict_json_reads_the_shared_fixture_as_the_website_does() {
    let fx: Value = serde_json::from_str(FIXTURE).expect("the fixture reads");
    let accepted = fx["accepted"].as_array().expect("accepted cases");
    let refused = fx["refused"].as_array().expect("refused cases");
    assert!(accepted.len() >= 10 && refused.len() >= 30, "the fixture lost cases");
    for c in accepted {
        let name = c["name"].as_str().unwrap();
        let got = parse(c["text"].as_str().unwrap()).unwrap_or_else(|e| panic!("{name}: refused ({e})"));
        assert_eq!(got, c["value"], "{name}");
    }
    for c in refused {
        let name = c["name"].as_str().unwrap();
        assert!(parse(c["text"].as_str().unwrap()).is_err(), "{name}: read");
    }
}

/// A NUMBER IS A WHOLE NUMBER WRITTEN AS ONE: serde_json hands the reader a float for a fraction,
/// an exponent, `-0` and a whole number past 64 bits alike, and every one is refused, while the
/// largest safe whole numbers of both signs read exactly.
#[test]
fn strict_json_refuses_every_number_a_float_would_hold() {
    for text in ["1.0", "1e0", "-0", "0.5", "18446744073709551616", "-9223372036854775809", "9007199254740992", "-9007199254740992"] {
        assert!(parse(text).is_err(), "{text}");
    }
    assert_eq!(parse("9007199254740991").unwrap(), Value::from(MAX_SAFE_INTEGER));
    assert_eq!(parse("-9007199254740991").unwrap(), Value::from(-(MAX_SAFE_INTEGER as i64)));
}

/// A CARRIED NUMBER COUNTS HOWEVER IT IS WRITTEN (the website's JSON.parse cannot tell 1.0 from 1):
/// whole and in range reads, anything else is nothing.
#[test]
fn strict_json_whole_number_takes_a_whole_number_however_written() {
    let n = |t: &str| whole_number(&serde_json::from_str::<Value>(t).unwrap());
    assert_eq!(n("1765000000000"), Some(1_765_000_000_000));
    assert_eq!(n("1765000000000.0"), Some(1_765_000_000_000));
    assert_eq!(n("1.765e12"), Some(1_765_000_000_000));
    assert_eq!(n("9007199254740991"), Some(MAX_SAFE_INTEGER));
    for t in ["9007199254740992", "9007199254740993", "-1", "1.5", "\"1\"", "null", "-0.5"] {
        assert_eq!(n(t), None, "{t}");
    }
    assert_eq!(n("-0"), Some(0), "-0 is the whole number 0 to a carrier, as JSON.parse reads it");
}

/// BASE64 IN ITS ONE SPELLING: padded, nothing but the alphabet, nothing in the unused bits.
#[test]
fn strict_json_canonical_b64_takes_only_the_one_spelling() {
    assert_eq!(canonical_b64("AAEC").as_deref(), Some(&[0u8, 1, 2][..]));
    assert_eq!(canonical_b64("AAE=").as_deref(), Some(&[0u8, 1][..]));
    assert_eq!(canonical_b64("").as_deref(), Some(&[][..]));
    for t in ["AAE", "AAF=", " AAEC", "AAEC ", "AA\nEC", "AAE==", "AA-_", "AAE=AAEC"] {
        assert_eq!(canonical_b64(t), None, "{t:?}");
    }
    assert!(is_lower_hex("00ff"));
    for t in ["", "0", "00FF", "0g", " 00", "00 "] {
        assert!(!is_lower_hex(t), "{t:?}");
    }
}
