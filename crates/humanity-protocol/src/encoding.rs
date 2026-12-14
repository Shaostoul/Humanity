//! Canonical CBOR encoding and decoding.
//!
//! Implements the rules from `docs/reference/canonical_cbor_rules.md`:
//! - Deterministic map key ordering (shorter encoding first, then lexicographic)
//! - Definite-length only (no indefinite-length strings/arrays/maps)
//! - Shortest integer encoding
//! - No floating point
//! - No CBOR tags (unless a future schema allows them)
//! - UTF-8 text strings only

use ciborium::Value;

use crate::error::{Error, Result};

/// Encode a CBOR Value to canonical bytes.
///
/// The value must already use canonical types (no floats, no tags).
/// Map keys are sorted by canonical CBOR rules before encoding.
pub fn to_canonical_bytes(value: &Value) -> Result<Vec<u8>> {
    let canonical = canonicalize(value)?;
    let mut buf = Vec::new();
    ciborium::into_writer(&canonical, &mut buf)
        .map_err(|e| Error::CborEncode(e.to_string()))?;
    Ok(buf)
}

/// The most arrays and maps a decoded value may sit inside. Organisation payloads nest four deep at
/// most, the deepest signed payload (a group's epoch key) three; the limit is ours, held the same by
/// the website's `decodeCanonicalCbor`, so the apps never disagree about where a library's own
/// recursion limit falls (ciborium's is 256).
pub const STRICT_MAX_NESTING: usize = 16;

/// Decode bytes that must be EXACTLY the canonical encoding of the value they hold: the validator
/// docs/reference/canonical_cbor_rules.md asks for ("Prohibited encodings"), so the desktop, the
/// relay and the website reading the same signed or stored bytes read the same thing. The ONE
/// decoder (BUG-516 added it for organisations; BUG-517, 2026-12-13, removed the plain decode that
/// stood beside it, which read a repeated key, unsorted keys, a float or bytes left over, and gave
/// this one its name). The website's twin is `decodeCanonicalCbor` in web/shared/canonical-cbor.js,
/// and scripts/tests/fixtures/signed-object-canonical-v1.json holds the three to one answer.
/// Refused, as [`Error::CborDecode`] when ciborium cannot read the bytes at all and
/// [`Error::CanonicalViolation`] otherwise:
/// - a repeated map key at any depth, checked on its own: [`to_canonical_bytes`] keeps duplicates,
///   so two equal keys already in order would otherwise survive the round trip below;
/// - a map key that is not text (the rules allow bytes only where a schema asks for them, and none
///   strictly read does);
/// - a value inside more than [`STRICT_MAX_NESTING`] arrays and maps;
/// - and anything whose canonical re-encoding is not, byte for byte, the bytes given: unsorted keys,
///   a longer integer or length than needed, an indefinite length, a float, a tag, bytes left over.
pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Value> {
    let value: Value = ciborium::from_reader(bytes).map_err(|e| Error::CborDecode(e.to_string()))?;
    check_keys_and_nesting(&value, 0)?;
    if to_canonical_bytes(&value)? != bytes {
        return Err(Error::CanonicalViolation("the bytes are not the canonical encoding of what they hold".into()));
    }
    Ok(value)
}

/// Every map key text and unique, and nothing inside more than [`STRICT_MAX_NESTING`] containers;
/// `nesting` is how many `value` sits inside.
fn check_keys_and_nesting(value: &Value, nesting: usize) -> Result<()> {
    if nesting > STRICT_MAX_NESTING {
        return Err(Error::CanonicalViolation(format!("nested more than {STRICT_MAX_NESTING} deep")));
    }
    match value {
        Value::Array(items) => items.iter().try_for_each(|v| check_keys_and_nesting(v, nesting + 1)),
        Value::Map(entries) => {
            let mut seen = std::collections::BTreeSet::new();
            for (k, v) in entries {
                let Value::Text(k) = k else {
                    return Err(Error::CanonicalViolation("a map key that is not text".into()));
                };
                if !seen.insert(k.as_str()) {
                    return Err(Error::CanonicalViolation(format!("the map key {k:?} appears twice")));
                }
                check_keys_and_nesting(v, nesting + 1)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Recursively canonicalize a CBOR Value:
/// - Sort map keys by canonical CBOR ordering
/// - Reject floats and tags
fn canonicalize(value: &Value) -> Result<Value> {
    match value {
        // Primitives — pass through
        Value::Integer(_) => Ok(value.clone()),
        Value::Bool(_) => Ok(value.clone()),
        Value::Null => Ok(value.clone()),
        Value::Bytes(b) => Ok(Value::Bytes(b.clone())),
        Value::Text(s) => Ok(Value::Text(s.clone())),

        // Arrays — canonicalize each element
        Value::Array(arr) => {
            let canonical: Result<Vec<Value>> = arr.iter().map(canonicalize).collect();
            Ok(Value::Array(canonical?))
        }

        // Maps — canonicalize values and sort keys
        Value::Map(entries) => {
            let mut canonical_entries: Vec<(Value, Value)> = Vec::with_capacity(entries.len());
            for (k, v) in entries {
                let ck = canonicalize(k)?;
                let cv = canonicalize(v)?;
                canonical_entries.push((ck, cv));
            }
            // Sort by canonical CBOR key ordering:
            // 1. Shorter encoded key first
            // 2. Lexicographic comparison of encoded bytes
            canonical_entries.sort_by(|(a, _), (b, _)| {
                let a_bytes = encode_for_sorting(a);
                let b_bytes = encode_for_sorting(b);
                a_bytes.len().cmp(&b_bytes.len()).then(a_bytes.cmp(&b_bytes))
            });
            Ok(Value::Map(canonical_entries))
        }

        // Floats — prohibited
        Value::Float(_) => Err(Error::CanonicalViolation(
            "floating point numbers are prohibited in canonical objects".into(),
        )),

        // Tags — prohibited by default
        Value::Tag(_, _) => Err(Error::CanonicalViolation(
            "CBOR tags are prohibited unless explicitly permitted by schema".into(),
        )),

        _ => Err(Error::CanonicalViolation(format!(
            "unsupported CBOR type: {:?}",
            value
        ))),
    }
}

/// Encode a value to bytes for sorting purposes.
/// Used internally for canonical map key ordering.
fn encode_for_sorting(value: &Value) -> Vec<u8> {
    let mut buf = Vec::new();
    // This should not fail for values we've already validated
    let _ = ciborium::into_writer(value, &mut buf);
    buf
}

/// Helper: build a CBOR map from key-value pairs.
/// Keys are text strings. Values are any CBOR Value.
/// The resulting map is NOT yet canonicalized — call `to_canonical_bytes`
/// to get canonical output.
pub fn cbor_map(entries: Vec<(&str, Value)>) -> Value {
    Value::Map(
        entries
            .into_iter()
            .map(|(k, v)| (Value::Text(k.to_string()), v))
            .collect(),
    )
}

/// Helper: convert a u64 to a CBOR integer value.
pub fn cbor_int(n: u64) -> Value {
    Value::Integer(n.into())
}

/// Helper: convert bytes to a CBOR bytes value.
pub fn cbor_bytes(b: &[u8]) -> Value {
    Value::Bytes(b.to_vec())
}

/// Helper: convert a string to a CBOR text value.
pub fn cbor_text(s: &str) -> Value {
    Value::Text(s.to_string())
}

/// The shared fixture scripts/tests/fixtures/signed-object-canonical-v1.json (BUG-517) for every
/// crate's tests: the desktop's and the relay's readers of a signed object read its objects, this
/// crate's decoder its payloads (`tests::the_shared_fixture_reads_alike`), the website both
/// (scripts/tests/signed-object-canonical-web.test.js).
#[cfg(any(test, feature = "test-support"))]
pub mod fixture {
    use ciborium::Value;

    /// The fixture, parsed.
    pub fn signed_object_canonical() -> serde_json::Value {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/signed-object-canonical-v1.json");
        serde_json::from_str(&std::fs::read_to_string(path).expect("the fixture is there")).expect("the fixture is JSON")
    }

    /// The tagged form the fixture writes a decoded value in (its generator,
    /// scripts/gen-signed-object-canonical-fixture.mjs, says how): an integer `{"int": "<decimal>"}`,
    /// text a string, bytes `{"bytes": "<hex>"}`, an array an array, a map `{"map": [[k, v], ...]}`
    /// in the order decoded, true, false and null as themselves.
    pub fn tagged(v: &Value) -> serde_json::Value {
        use serde_json::json;
        match v {
            Value::Null => serde_json::Value::Null,
            Value::Bool(b) => json!(b),
            Value::Integer(i) => json!({ "int": i128::from(*i).to_string() }),
            Value::Text(t) => json!(t),
            Value::Bytes(b) => json!({ "bytes": hex::encode(b) }),
            Value::Array(items) => serde_json::Value::Array(items.iter().map(tagged).collect()),
            Value::Map(entries) => json!({ "map": entries.iter().map(|(k, v)| json!([tagged(k), tagged(v)])).collect::<Vec<_>>() }),
            other => json!({ "not_in_a_canonical_value": format!("{other:?}") }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_map_key_ordering() {
        // Keys should be sorted: shorter encoding first, then lexicographic
        let map = cbor_map(vec![
            ("z", cbor_int(1)),
            ("a", cbor_int(2)),
            ("bb", cbor_int(3)),
        ]);
        let bytes = to_canonical_bytes(&map).unwrap();
        let decoded = from_canonical_bytes(&bytes).unwrap();

        if let Value::Map(entries) = decoded {
            // Single-char keys "a" and "z" come before "bb" (shorter encoding)
            // Among single-char keys, "a" < "z" lexicographically
            let keys: Vec<String> = entries
                .iter()
                .map(|(k, _)| match k {
                    Value::Text(s) => s.clone(),
                    _ => panic!("expected text key"),
                })
                .collect();
            assert_eq!(keys, vec!["a", "z", "bb"]);
        } else {
            panic!("expected map");
        }
    }

    #[test]
    fn reject_floats() {
        let val = Value::Float(3.14);
        assert!(to_canonical_bytes(&val).is_err());
    }

    #[test]
    fn reject_tags() {
        let val = Value::Tag(1, Box::new(Value::Integer(42.into())));
        assert!(to_canonical_bytes(&val).is_err());
    }

    /// The decoder takes what the encoder writes and refuses each prohibited encoding the rules name,
    /// the repeated key among them (the organisation fixture holds the same cases signed, for both
    /// apps: org::tests::a_payload_not_in_its_one_form_is_refused_by_name).
    ///
    /// Red first, 2026-12-10 (as the strict read beside the plain one): with the round-trip
    /// comparison taken out, "unsorted keys is refused" failed; with only the repeated-key check taken
    /// out, "a repeated key already in order is refused" failed (the round trip keeps both pairs, so it
    /// cannot see them), and the signed fixture's three repeated keys applied (the payload's and the
    /// founding's as "Alpha", the event's). BUG-517 (2026-12-13) made it the one decoder.
    #[test]
    fn the_decoder_refuses_every_prohibited_encoding() {
        let good = to_canonical_bytes(&cbor_map(vec![("a", cbor_int(1)), ("bb", cbor_text("x"))])).unwrap();
        assert!(from_canonical_bytes(&good).is_ok(), "what the encoder writes is read");
        let deep = (0..STRICT_MAX_NESTING).fold(cbor_int(1), |v, _| Value::Array(vec![v]));
        assert!(from_canonical_bytes(&to_canonical_bytes(&deep).unwrap()).is_ok(), "{STRICT_MAX_NESTING} arrays deep is read");
        let too_deep = Value::Array(vec![deep]);
        let cases: [(&str, Vec<u8>); 10] = [
            ("a repeated key already in order", vec![0xa2, 0x61, b'a', 0x01, 0x61, b'a', 0x02]),
            ("unsorted keys", vec![0xa2, 0x62, b'b', b'b', 0x01, 0x61, b'a', 0x02]),
            ("a longer integer than needed", vec![0xa1, 0x61, b'a', 0x18, 0x05]),
            ("a longer text length than needed", vec![0xa1, 0x61, b'a', 0x78, 0x01, b'x']),
            ("an indefinite-length map", vec![0xbf, 0x61, b'a', 0x01, 0xff]),
            ("a float", vec![0xa1, 0x61, b'a', 0xfb, 0x3f, 0xf0, 0, 0, 0, 0, 0, 0]),
            ("a tag", vec![0xc1, 0x01]),
            ("bytes left over", vec![0xa1, 0x61, b'a', 0x01, 0x00]),
            ("a key that is not text", vec![0xa1, 0x01, 0x02]),
            ("nested too deep", to_canonical_bytes(&too_deep).unwrap()),
        ];
        for (what, bytes) in cases {
            assert!(ciborium::from_reader::<Value, _>(&bytes[..]).is_ok(), "{what}: ciborium alone reads it (so the decoder's own checks are what refuse it)");
            assert!(from_canonical_bytes(&bytes).is_err(), "{what} is refused");
        }
    }

    /// THE SHARED FIXTURE (BUG-517): every payload in scripts/tests/fixtures/signed-object-canonical-
    /// v1.json is refused, or read to the value written beside it, by this decoder exactly as by the
    /// website's decodeCanonicalCbor (scripts/tests/signed-object-canonical-web.test.js). The desktop
    /// and the relay both read through this one function.
    ///
    /// Red first, 2026-12-13, with the plain `from_canonical_bytes` of feb0a73f5: 16 of the 28 read
    /// otherwise, every refused case but the four ciborium itself cannot read (both repeated keys,
    /// the unsorted keys, the longer integer, negative integer and text length, the three indefinite
    /// lengths, the three floats, the tag, the bytes left over, the key that is not text and 17 deep
    /// all read).
    #[test]
    fn the_shared_fixture_reads_alike() {
        let mut wrong = Vec::new();
        for c in fixture::signed_object_canonical()["payloads"].as_array().unwrap() {
            let bytes = hex::decode(c["hex"].as_str().unwrap()).unwrap();
            let got = from_canonical_bytes(&bytes).ok().map(|v| fixture::tagged(&v)).unwrap_or(serde_json::Value::Null);
            let want = if c["read"].as_bool().unwrap() { c["value"].clone() } else { serde_json::Value::Null };
            if got != want {
                wrong.push(format!("{}: {}", c["name"].as_str().unwrap(), if got.is_null() { "refused".into() } else { format!("read {got}") }));
            }
        }
        assert!(wrong.is_empty(), "read otherwise than the record says: {wrong:#?}");
    }

    #[test]
    fn roundtrip_simple_values() {
        let val = cbor_map(vec![
            ("name", cbor_text("test")),
            ("count", cbor_int(42)),
            ("data", cbor_bytes(&[0xDE, 0xAD])),
        ]);
        let bytes = to_canonical_bytes(&val).unwrap();
        let decoded = from_canonical_bytes(&bytes).unwrap();
        // Re-encode to verify stability
        let bytes2 = to_canonical_bytes(&decoded).unwrap();
        assert_eq!(bytes, bytes2, "canonical encoding must be stable across roundtrips");
    }
}
