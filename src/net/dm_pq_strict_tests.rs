//! A DM'S ENVELOPE AND ITS SIGNED INNER PART, READ THE SAME IN BOTH APPS (BUG-517, 2026-12-13).
//!
//! The shared fixture scripts/tests/fixtures/dm-inner-strict-v1.json (written by
//! scripts/gen-strict-json-fixtures.mjs, every signature real ML-DSA-65) holds texts the desktop
//! and the website read differently until BUG-517 (a `ts` written `1.0`, base64 respelled, a key
//! named twice, a byte-order mark, a byte that is not UTF-8...), each with the one answer both apps
//! now give. scripts/tests/dm-inner-strict-web.test.js holds the website's reader to the same file.

use super::*;

const FIXTURE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/dm-inner-strict-v1.json"));

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("the fixture is JSON")
}

/// The plaintext an inner case opens to.
fn plain_of(c: &serde_json::Value) -> Vec<u8> {
    match (c.get("plain").and_then(|p| p.as_str()), c.get("plain_b64").and_then(|p| p.as_str())) {
        (Some(text), None) => text.as_bytes().to_vec(),
        (None, Some(b64)) => B64.decode(b64).expect("plain_b64 is base64"),
        _ => panic!("{}: a case is `plain` or `plain_b64`", c["name"]),
    }
}

/// What a read gave, as the fixture writes it: the inner part's fields, cert null when none.
fn shown(inner: &DmInner) -> serde_json::Value {
    serde_json::json!({ "from": inner.from, "to": inner.to, "ts": inner.ts, "text": inner.text, "cert": inner.cert })
}

/// EVERY INNER CASE: the plaintext read as the desktop reads what an envelope opened to (UTF-8,
/// then the inner part and its signature), accepted with exactly the fixture's fields or refused
/// with exactly its word.
#[test]
fn strict_dm_inner_cases_read_as_the_shared_fixture_says() {
    let fx = fixture();
    let cases = fx["inner"].as_array().expect("inner cases");
    assert!(cases.len() >= 30, "the fixture lost cases");
    let mut wrong = Vec::new();
    for c in cases {
        let name = c["name"].as_str().unwrap();
        let got = plain_text(plain_of(c)).and_then(|text| read_inner(&text));
        let want = c["refused"].as_str();
        match (&got, want) {
            (Ok(inner), None) if shown(inner) == c["result"] => {}
            (Err(word), Some(w)) if *word == w => {}
            _ => wrong.push(format!("{name}: got {:?}, the fixture says {}", got.as_ref().map(shown), want.unwrap_or("accepted"))),
        }
    }
    assert!(wrong.is_empty(), "{} case(s) read otherwise:\n{}", wrong.len(), wrong.join("\n"));
}

/// EVERY ENVELOPE CASE: opened with the recipient's DM key, accepted with the inner part the
/// fixture names or refused with its word.
#[test]
fn strict_dm_envelope_cases_open_as_the_shared_fixture_says() {
    let fx = fixture();
    let me = DmPqKeypair::from_bip39_seed(&[fx["recipient_master_byte"].as_u64().unwrap() as u8; 32]).unwrap();
    let cases = fx["envelope"].as_array().expect("envelope cases");
    assert!(cases.len() >= 12, "the fixture lost cases");
    let mut wrong = Vec::new();
    for c in cases {
        let name = c["name"].as_str().unwrap();
        let got = open_v2_word(&me, c["text"].as_str().unwrap()).and_then(|text| read_inner(&text));
        let want = c["refused"].as_str();
        match (&got, want) {
            (Ok(inner), None) if shown(inner) == c["result"] => {}
            (Err(word), Some(w)) if *word == w => {}
            _ => wrong.push(format!("{name}: got {:?}, the fixture says {}", got.as_ref().map(shown), want.unwrap_or("accepted"))),
        }
    }
    assert!(wrong.is_empty(), "{} case(s) opened otherwise:\n{}", wrong.len(), wrong.join("\n"));
}

/// THE OLD DOORS SAY THE SAME: `parse_verify_inner` and `open_v2`, which every caller uses, give
/// exactly the verdicts of the word-giving readers (the red-first run went through these two).
#[test]
fn strict_dm_parse_verify_inner_and_open_v2_agree_with_the_fixture() {
    let fx = fixture();
    let me = DmPqKeypair::from_bip39_seed(&[fx["recipient_master_byte"].as_u64().unwrap() as u8; 32]).unwrap();
    let mut wrong = Vec::new();
    for c in fx["inner"].as_array().unwrap() {
        let got = String::from_utf8(plain_of(c)).map_err(|e| e.to_string()).and_then(|text| parse_verify_inner(&text));
        if got.is_ok() != c["refused"].is_null() || got.as_ref().is_ok_and(|inner| shown(inner) != c["result"]) {
            wrong.push(format!("inner: {}: {}", c["name"], got.as_ref().map(shown).unwrap_or_else(|e| serde_json::Value::String(e.clone()))));
        }
    }
    for c in fx["envelope"].as_array().unwrap() {
        let got = open_v2(&me, c["text"].as_str().unwrap()).and_then(|text| parse_verify_inner(&text));
        if got.is_ok() != c["refused"].is_null() || got.as_ref().is_ok_and(|inner| shown(inner) != c["result"]) {
            wrong.push(format!("envelope: {}: {}", c["name"], got.as_ref().map(shown).unwrap_or_else(|e| serde_json::Value::String(e.clone()))));
        }
    }
    assert!(wrong.is_empty(), "{} case(s) read otherwise:\n{}", wrong.len(), wrong.join("\n"));
}

/// THE DESKTOP'S OWN WRITERS PASS THE STRICT READER: a padded DM, a friendship-pass note and an
/// envelope sealed to me, as this app writes them.
#[test]
fn strict_dm_what_the_desktop_writes_reads_back() {
    let seed = [11u8; 32];
    let me = DmPqKeypair::from_bip39_seed(&[22u8; 32]).unwrap();
    let from = hex::encode(pq_crypto::DilithiumKeypair::from_seed(&pq_crypto::derive_dilithium_seed(&seed)).public_key());
    let to = "ab".repeat(1952);
    let text = "Gr\u{fc}\u{df}e \u{1f30d}";
    let plain = build_signed_inner(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), &from, &to, 1_763_500_000_000, text).unwrap();
    let inner = read_inner(&plain).expect("a padded DM reads");
    assert_eq!((inner.ts, inner.text.as_str(), inner.cert.as_deref()), (1_763_500_000_000, text, None));
    let with_cert = build_signed_inner_ext(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), &from, &to, 5, CTL_FRIEND_CERT, Some("{\"pass\":1}")).unwrap();
    assert_eq!(read_inner(&with_cert).expect("a pass note reads").cert.as_deref(), Some("{\"pass\":1}"));
    let envelope = seal_v2(&me.public_base64(), &plain).unwrap();
    assert_eq!(open_v2_word(&me, &envelope).as_deref(), Ok(plain.as_str()));
}
