//! TODAY'S DM FORMAT, BYTE FOR BYTE (2026-11-29). The forward-secrecy work
//! (docs/design/dm-forward-secrecy.md) starts here, in the order the operator set on 2026-11-16:
//! conformance tests first, so every later change to direct messages is proven against what ships
//! today rather than against itself.
//!
//! The cross tests beside this file (dm_pq_cross_tests.rs) prove that each app OPENS the other's
//! envelope. They cannot pin bytes: ML-KEM encapsulation and the AES-GCM nonce are random, so no
//! two seals are alike. These pin them. From fixed randomness (the encapsulation's 32-byte `m`, the
//! 12-byte nonce) and fixed identities, every byte this module writes is fixed, and the website's
//! known-answer test (scripts/tests/dm-v2-kat.test.js) holds the website's code to the same answers:
//!
//! - the signed words (`hum/dm/v2\nfrom\nto\nts\ntext`), by length and BLAKE3;
//! - the ML-DSA-65 signature over them (this module signs with the deterministic variant; the
//!   website's test signs the same words with noble's deterministic variant and must get the same
//!   bytes, which proves the two apps sign the very same words);
//! - the padded inner payload's length (the size buckets, measured in UTF-8 bytes on both: BUG-328)
//!   and its exact bytes as THIS module writes them (serde_json, keys sorted; the website writes the
//!   same fields in insertion order, pinned by its own test, and each app reads either);
//! - for each copy (the recipient's, and the sender's own for their other devices): the ML-KEM-768
//!   ciphertext and shared secret from the fixed `m`, the AES key (BLAKE3 `derive_key("hum/dm-aes/v1")`),
//!   the AES-256-GCM body and the whole wire envelope;
//! - one inner payload in full (`rust_inner_json` of the first case), which the website's test seals
//!   with its own pqDmSeal from the same randomness and must get this module's body byte for byte.
//!
//! The cases cover plain ASCII, two-, three- and four-byte UTF-8, a friendship-pass note (the `cert`
//! field outside the signature), the 16,384 bucket's exact edge and one byte past it, and a payload
//! past the largest bucket (sent unpadded).
//!
//! The fixture is scripts/tests/fixtures/dm-v2-kat.json. Its inputs and this module's answers are
//! written by `write_the_rust_kat` below, the website's answers by scripts/dm-v2-kat-fixture.mjs:
//!
//!   node scripts/lib-tests.js --crate humanity-engine write_the_rust_kat --ignored
//!   node scripts/dm-v2-kat-fixture.mjs
//!
//! Rewrite it only for an intended change of the format: until the v3 cutover the answers here ARE
//! the format, and a change that moves one of them is a change both apps must make together.

use super::*;
use ml_kem::{array::Array, kem::Key, EncapsulationKey, MlKem768};

const FIXTURE: &str = "dm-v2-kat.json";
const SENDER_MASTER_BYTE: u8 = 11;
const RECIPIENT_MASTER_BYTE: u8 = 22;
const TS_BASE: u64 = 1_763_500_000_000;
/// German, French, Japanese and an emoji (two-, three- and four-byte UTF-8), written with escapes
/// so the source stays plain ASCII.
const UTF8_TEXT: &str = "cross-check: Gr\u{fc}\u{df}e, caf\u{e9}, \u{65e5}\u{672c}\u{8a9e}, \u{1f30d}";
/// A friendship pass's shape, carried in the `cert` field beside the signed words. Sealing and
/// opening never check it (the store does, against `from`), so a fixed text pins the field's place.
const CERT: &str = r#"{"aud":"kat.example","may":"invite,message,trade,voice_message","serial":"00112233445566778899aabbccddeeff","sig":"AAAA","v":3}"#;

/// The fixture's path: in the folder HOS_PQ_CROSS_DIR names when it is set (how a changed copy is
/// run to see these tests red; the website's test reads the same variable), else the repo's.
fn fixture_path() -> std::path::PathBuf {
    match std::env::var_os("HOS_PQ_CROSS_DIR") {
        Some(dir) => std::path::PathBuf::from(dir).join(FIXTURE),
        None => std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures").join(FIXTURE),
    }
}

fn read_fixture() -> serde_json::Value {
    let path = fixture_path();
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{} is there: {e}", path.display()));
    serde_json::from_str(&text).expect("the fixture is JSON")
}

fn b3(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

/// A person's Dilithium3 identity (hex) from the master seed `[byte; 32]`.
fn identity_hex(byte: u8) -> String {
    hex::encode(pq_crypto::DilithiumKeypair::from_seed(&pq_crypto::derive_dilithium_seed(&[byte; 32])).public_key())
}

/// A person's Kyber768 DM keypair from the master seed `[byte; 32]`.
fn dm_keypair(byte: u8) -> DmPqKeypair {
    DmPqKeypair::from_bip39_seed(&[byte; 32]).expect("the DM keypair")
}

/// ML-KEM-768 encapsulation from the fixed randomness `m` (FIPS 203 ML-KEM.Encaps_internal, held to
/// NIST's vectors by pq_acvp_tests.rs), to a base64 key parsed the way `pq_crypto::encapsulate_to`
/// parses it. `encapsulate_deterministic` is public in ml-kem 0.3.4 (documented only under its
/// `hazmat` feature, which is off): used in tests and nowhere else.
fn encapsulate_from(ek_b64: &str, m: &[u8; 32]) -> (Vec<u8>, [u8; 32]) {
    let ek_bytes = B64.decode(ek_b64).expect("base64 key");
    let key_arr: Key<EncapsulationKey<MlKem768>> = Array::try_from(ek_bytes.as_slice()).expect("a 1184-byte key");
    let ek = EncapsulationKey::<MlKem768>::new(&key_arr).expect("a valid key");
    let (ct, ss) = ek.encapsulate_deterministic(&Array::from(*m));
    let mut out = [0u8; 32];
    out.copy_from_slice(ss.as_slice());
    (ct.as_slice().to_vec(), out)
}

/// One case's inputs.
struct Case {
    name: &'static str,
    ts: u64,
    text: String,
    /// How the fixture writes the text: `{"text": ...}` or, for the long ones, `{"text_repeat": ...}`.
    text_json: serde_json::Value,
    cert: Option<&'static str>,
}

/// The inner payload as this module builds it for a case.
fn inner_of(case: &Case) -> String {
    build_signed_inner_ext(
        &crate::net::keys::IdentityKeys::from_seed(&[SENDER_MASTER_BYTE; 32]).unwrap(),
        &identity_hex(SENDER_MASTER_BYTE),
        &identity_hex(RECIPIENT_MASTER_BYTE),
        case.ts,
        &case.text,
        case.cert,
    )
    .expect("the signed inner payload")
}

/// The length of an inner payload without its `pad` field: what the bucket is chosen from.
fn bare_len(inner_json: &str) -> usize {
    let mut v: serde_json::Value = serde_json::from_str(inner_json).expect("inner JSON");
    v.as_object_mut().expect("an object").remove("pad");
    v.to_string().len()
}

/// The cases, in the fixture's order. The two edge cases are sized from this module's own bare
/// payload (same identities, same time) so the first lands exactly on the 16,384 bucket's edge
/// (`bare + 12 == 16_384`, padded with nothing) and the second one byte past it.
fn cases() -> Vec<Case> {
    let plain = |name, i: u64, text: &str, cert| Case {
        name,
        ts: TS_BASE + i,
        text: text.to_string(),
        text_json: serde_json::json!({ "text": text }),
        cert,
    };
    let repeat = |name, i: u64, ch: char, count: usize| Case {
        name,
        ts: TS_BASE + i,
        text: ch.to_string().repeat(count),
        text_json: serde_json::json!({ "text_repeat": { "char": ch.to_string(), "count": count } }),
        cert: None,
    };
    let edge_ts = TS_BASE + 3;
    let empty = Case { name: "", ts: edge_ts, text: String::new(), text_json: serde_json::Value::Null, cert: None };
    let at_edge = 16_384 - 12 - bare_len(&inner_of(&empty));
    vec![
        plain("short_ascii", 0, "ok", None),
        plain("utf8_two_three_four_byte", 1, UTF8_TEXT, None),
        plain("friendship_pass_note", 2, CTL_FRIEND_CERT, Some(CERT)),
        repeat("at_the_16384_edge", 3, 'x', at_edge),
        repeat("one_byte_past_the_16384_edge", 4, 'x', at_edge + 1),
        // Past the 65,536 bucket (the largest since 2026-12-09, the organisation door's D6).
        repeat("past_the_largest_bucket", 5, 'y', 56_000),
    ]
}

/// The fixed randomness of copy `c` (0 the recipient's, 1 the sender's own) of case `i`.
fn randomness(i: usize, c: usize) -> ([u8; 32], [u8; 12]) {
    ([0x40 + (2 * i + c) as u8; 32], [0x80 + (2 * i + c) as u8; 12])
}

/// Everything this module makes for one case: its inputs, the answers both apps share, and this
/// module's own bytes. (The website's own bytes, `web_*`, are written by its script.)
fn rust_case(i: usize, case: &Case) -> serde_json::Value {
    let from = identity_hex(SENDER_MASTER_BYTE);
    let to = identity_hex(RECIPIENT_MASTER_BYTE);
    let preimage = sig_preimage(&from, &to, case.ts, &case.text);
    let inner = inner_of(case);
    let parsed: serde_json::Value = serde_json::from_str(&inner).expect("inner JSON");
    let sig = B64.decode(parsed["sig"].as_str().expect("sig")).expect("sig base64");
    let mut copies = Vec::new();
    for (c, (to_whom, master)) in [("recipient", RECIPIENT_MASTER_BYTE), ("sender", SENDER_MASTER_BYTE)].into_iter().enumerate() {
        let (m, nonce) = randomness(i, c);
        let (ct, ss) = encapsulate_from(&dm_keypair(master).public_base64(), &m);
        let sealed = seal_with(&ct, &ss, &nonce, &inner).expect("sealed");
        let body = B64.decode(&sealed.ct_b64).expect("body base64");
        let envelope = envelope_v2(&sealed);
        copies.push(serde_json::json!({
            "to": to_whom,
            "m_hex": hex::encode(m),
            "nonce_hex": hex::encode(nonce),
            "ek_ct_blake3": b3(&ct),
            "ss_hex": hex::encode(ss),
            "aes_key_hex": hex::encode(blake3::derive_key(DM_AES_DOMAIN, &ss)),
            "body_len": body.len(),
            "rust_body_blake3": b3(&body),
            "rust_envelope_len": envelope.len(),
            "rust_envelope_blake3": b3(envelope.as_bytes()),
        }));
    }
    let mut out = case.text_json.clone();
    let o = out.as_object_mut().expect("an object");
    o.insert("name".into(), case.name.into());
    o.insert("ts".into(), case.ts.into());
    o.insert("cert".into(), case.cert.map(serde_json::Value::from).unwrap_or(serde_json::Value::Null));
    o.insert("preimage_len".into(), preimage.len().into());
    o.insert("preimage_blake3".into(), b3(preimage.as_bytes()).into());
    o.insert("sig_blake3".into(), b3(&sig).into());
    o.insert("inner_len".into(), inner.len().into());
    o.insert("rust_inner_blake3".into(), b3(inner.as_bytes()).into());
    if i == 0 {
        o.insert("rust_inner_json".into(), inner.clone().into());
    }
    o.insert("copies".into(), copies.into());
    out
}

/// WRITES scripts/tests/fixtures/dm-v2-kat.json's inputs and this module's answers, keeping the
/// website's (`web_*`, written by scripts/dm-v2-kat-fixture.mjs) where a case and copy are unchanged.
/// Run only for an intended change of the format (see the module's notes).
#[test]
#[ignore = "writes scripts/tests/fixtures/dm-v2-kat.json; run: node scripts/lib-tests.js --crate humanity-engine write_the_rust_kat --ignored"]
fn write_the_rust_kat() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures").join(FIXTURE);
    let old: serde_json::Value = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let mut new_cases = Vec::new();
    for (i, case) in cases().iter().enumerate() {
        let mut rc = rust_case(i, case);
        // Keep the website's answers for a case whose inputs did not change.
        if let Some(prev) = old["cases"].as_array().and_then(|a| a.get(i)) {
            let same_inputs = ["name", "ts", "text", "text_repeat", "cert"].iter().all(|k| prev.get(*k) == rc.get(*k))
                && (0..2).all(|c| prev["copies"][c]["m_hex"] == rc["copies"][c]["m_hex"] && prev["copies"][c]["nonce_hex"] == rc["copies"][c]["nonce_hex"]);
            if same_inputs {
                for (k, v) in prev.as_object().into_iter().flatten().filter(|(k, _)| k.starts_with("web_")) {
                    rc[k.as_str()] = v.clone();
                }
                for c in 0..2 {
                    for (k, v) in prev["copies"][c].as_object().into_iter().flatten().filter(|(k, _)| k.starts_with("web_")) {
                        rc["copies"][c][k.as_str()] = v.clone();
                    }
                }
            }
        }
        new_cases.push(rc);
    }
    let fx = serde_json::json!({
        "about": "Today's sealed-sender v2 DM pinned byte for byte from fixed randomness (2026-11-29, the forward-secrecy work's conformance step). \
                  Inputs: the identities from [byte; 32] master seeds, each case's time and text, and each copy's ML-KEM randomness m and AES-GCM nonce. \
                  Shared answers (both apps must reproduce them): the signed words, the deterministic ML-DSA-65 signature, the padded inner length, \
                  each copy's ML-KEM ciphertext, shared secret, AES key and body length. rust_* are the desktop's bytes (src/net/dm_pq.rs, checked by \
                  src/net/dm_pq_kat_tests.rs), web_* the website's (web/chat/crypto.js pqBuildDmPuts and pq.js pqDmSeal, checked by \
                  scripts/tests/dm-v2-kat.test.js); the two write the inner payload's and the envelope's JSON keys in a different order, so their \
                  inner, body and envelope bytes differ while every shared answer agrees, and the website seals rust_inner_json to rust_body_blake3.",
        "written_by": {
            "rust": "src/net/dm_pq_kat_tests.rs write_the_rust_kat",
            "web": "scripts/dm-v2-kat-fixture.mjs",
        },
        "sender_master_byte": SENDER_MASTER_BYTE,
        "recipient_master_byte": RECIPIENT_MASTER_BYTE,
        "sender_kyber_b64": dm_keypair(SENDER_MASTER_BYTE).public_base64(),
        "recipient_kyber_b64": dm_keypair(RECIPIENT_MASTER_BYTE).public_base64(),
        "buckets": DM_PAD_BUCKETS,
        "cases": new_cases,
    });
    std::fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&fx).unwrap())).expect("the fixture is written");
}

/// EVERY BYTE THIS MODULE WRITES FOR A DM IS THE PINNED ONE: for each case, the signed words, the
/// deterministic signature, the padded inner payload, and for both copies the encapsulation, the
/// AES key, the body and the whole envelope are what the fixture holds. A change to the DM format,
/// the padding, the KDF or the envelope's JSON fails here, naming the case, the copy and the field.
///
/// Seen red 2026-11-29 with one hex digit of `cases[1].copies[0].rust_envelope_blake3` changed in a
/// copy of the fixture (HOS_PQ_CROSS_DIR): "utf8_two_three_four_byte, recipient copy:
/// rust_envelope_blake3" failed; and with the edge case sized one byte longer in `cases()`:
/// "at_the_16384_edge: text_repeat" failed.
#[test]
fn every_byte_of_todays_dm_is_the_pinned_one() {
    let fx = read_fixture();
    assert_eq!(fx["sender_master_byte"], SENDER_MASTER_BYTE, "the fixture's sender");
    assert_eq!(fx["recipient_master_byte"], RECIPIENT_MASTER_BYTE, "the fixture's recipient");
    assert_eq!(fx["recipient_kyber_b64"].as_str(), Some(dm_keypair(RECIPIENT_MASTER_BYTE).public_base64().as_str()), "the recipient's DM key");
    assert_eq!(fx["sender_kyber_b64"].as_str(), Some(dm_keypair(SENDER_MASTER_BYTE).public_base64().as_str()), "the sender's DM key");
    assert_eq!(fx["buckets"], serde_json::json!(DM_PAD_BUCKETS), "the size buckets");
    let pinned = fx["cases"].as_array().expect("cases");
    let ours = cases();
    assert_eq!(pinned.len(), ours.len(), "the number of cases");
    for (i, case) in ours.iter().enumerate() {
        let now = rust_case(i, case);
        let want = &pinned[i];
        for k in ["name", "ts", "text", "text_repeat", "cert", "preimage_len", "preimage_blake3", "sig_blake3", "inner_len", "rust_inner_blake3", "rust_inner_json"] {
            assert_eq!(now.get(k), want.get(k), "{}: {k}", case.name);
        }
        for c in 0..2 {
            let who = now["copies"][c]["to"].as_str().unwrap_or("?").to_string();
            for k in ["to", "m_hex", "nonce_hex", "ek_ct_blake3", "ss_hex", "aes_key_hex", "body_len", "rust_body_blake3", "rust_envelope_len", "rust_envelope_blake3"] {
                assert_eq!(now["copies"][c].get(k), want["copies"][c].get(k), "{}, {who} copy: {k}", case.name);
            }
        }
    }
}

/// THE PINNED ENVELOPES ARE REAL ONES: each opens with its recipient's key through the module's own
/// `open_v2`, its signature verifies through `parse_verify_inner`, the sender's copy opens with the
/// sender's key (their other devices), and neither opens with the other's. So the fixture pins a
/// message the app accepts, not just a string. And the edges are where the fixture says: the edge
/// case is padded with nothing to exactly the 16,384 bucket (less the `"pad":""` field's own bytes),
/// one more byte goes to 32,768, and a payload past the largest bucket goes unpadded.
///
/// Seen red 2026-11-29 with the edge case sized one byte longer in `cases()`: "at_the_16384_edge
/// pads to 16,384" failed (it padded to 32,768).
#[test]
fn the_pinned_envelopes_open_and_the_edges_are_where_they_should_be() {
    let recipient = dm_keypair(RECIPIENT_MASTER_BYTE);
    let sender = dm_keypair(SENDER_MASTER_BYTE);
    let all = cases();
    for (i, case) in all.iter().enumerate() {
        let inner = inner_of(case);
        for (c, (mine, other)) in [(&recipient, &sender), (&sender, &recipient)].into_iter().enumerate() {
            let (m, nonce) = randomness(i, c);
            let (ct, ss) = encapsulate_from(&mine.public_base64(), &m);
            let envelope = envelope_v2(&seal_with(&ct, &ss, &nonce, &inner).expect("sealed"));
            let opened = open_v2(mine, &envelope).unwrap_or_else(|e| panic!("{} copy {c} opens: {e}", case.name));
            assert_eq!(opened, inner, "{} copy {c}: the payload comes back whole", case.name);
            let got = parse_verify_inner(&opened).unwrap_or_else(|e| panic!("{} copy {c} verifies: {e}", case.name));
            assert_eq!(got.text, case.text, "{}: the text", case.name);
            assert_eq!(got.cert.as_deref(), case.cert, "{}: the cert", case.name);
            assert!(open_v2(other, &envelope).is_err(), "{} copy {c}: the other key does not open it", case.name);
        }
    }
    let len_of = |name: &str| inner_of(all.iter().find(|c| c.name == name).expect("the case")).len();
    // A padded payload is the bucket less 3: the `"pad":""` field is 9 bytes, the rule reserves 12.
    assert_eq!(len_of("short_ascii"), 16_384 - 3, "a short message pads to 16,384");
    assert_eq!(len_of("at_the_16384_edge"), 16_384 - 3, "at_the_16384_edge pads to 16,384");
    assert_eq!(len_of("one_byte_past_the_16384_edge"), 32_768 - 3, "one byte more pads to 32,768");
    let past = all.iter().find(|c| c.name == "past_the_largest_bucket").expect("the case");
    let past_inner = inner_of(past);
    assert!(bare_len(&past_inner) + 12 > 65_536, "the long case is past the largest bucket");
    assert_eq!(past_inner.len(), bare_len(&past_inner) + 9, "and goes unpadded (an empty pad field)");
}

/// THE SPLIT CHANGED NOTHING: `seal` (random) and `seal_with` (the same steps from given randomness)
/// write the same shape, and a `seal` envelope opens exactly as before. (The byte equality of the two
/// paths cannot be tested directly, `seal`'s draws being random; `seal` is its two draws and a call
/// to `seal_with`, which is what the known answers pin.)
///
/// Seen red 2026-11-29 with `seal` passing an all-zero nonce to `seal_with`: "a fresh nonce every
/// time" failed.
#[test]
fn seal_is_its_two_draws_and_seal_with() {
    let recipient = dm_keypair(RECIPIENT_MASTER_BYTE);
    let a = seal(&recipient.public_base64(), "same shape").expect("sealed");
    assert_eq!(B64.decode(&a.ek_ct_b64).unwrap().len(), pq_crypto::KYBER_CIPHERTEXT_LEN);
    assert_eq!(B64.decode(&a.nonce_b64).unwrap().len(), 12);
    assert_eq!(B64.decode(&a.ct_b64).unwrap().len(), "same shape".len() + 16);
    assert_eq!(open(&recipient, &a.ek_ct_b64, &a.nonce_b64, &a.ct_b64).unwrap(), "same shape");
    let b = seal(&recipient.public_base64(), "same shape").expect("sealed");
    assert_ne!(a.ek_ct_b64, b.ek_ct_b64, "a fresh encapsulation every time");
    assert_ne!(a.nonce_b64, b.nonce_b64, "a fresh nonce every time");
}
