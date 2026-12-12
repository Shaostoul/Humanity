//! Canonical CBOR encoding and decoding.
//!
//! Implements the rules from `design/conformance/canonical_cbor_rules.md`:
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

/// Decode CBOR bytes to a Value. A plain decode: it does NOT check that the bytes are canonical (a
/// repeated map key, unsorted keys, a longer integer than needed, an indefinite length, a float or
/// bytes left over all decode). A reader whose answer must be the same in every app uses
/// [`from_canonical_bytes_strict`].
pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Value> {
    ciborium::from_reader(bytes)
        .map_err(|e| Error::CborDecode(e.to_string()))
}

/// The most arrays and maps a strictly read value may sit inside. Organisation payloads nest four
/// deep at most; the limit is ours, held the same by the website's `decodeCanonicalCborStrict`, so
/// the two apps never disagree about where a library's own recursion limit falls (ciborium's is 256).
pub const STRICT_MAX_NESTING: usize = 16;

/// Decode bytes that must be EXACTLY the canonical encoding of the value they hold: the validator
/// docs/reference/canonical_cbor_rules.md asks for ("Prohibited encodings"), so two apps reading the
/// same signed bytes read the same thing (BUG-516; the website's twin is
/// `decodeCanonicalCborStrict` in web/shared/canonical-cbor.js). Refused, as
/// [`Error::CanonicalViolation`]:
/// - a repeated map key at any depth, checked on its own: [`to_canonical_bytes`] keeps duplicates,
///   so two equal keys already in order would otherwise survive the round trip below;
/// - a map key that is not text (the rules allow bytes only where a schema asks for them, and none
///   strictly read does);
/// - a value inside more than [`STRICT_MAX_NESTING`] arrays and maps;
/// - and anything whose canonical re-encoding is not, byte for byte, the bytes given: unsorted keys,
///   a longer integer or length than needed, an indefinite length, a float, a tag, bytes left over.
pub fn from_canonical_bytes_strict(bytes: &[u8]) -> Result<Value> {
    let value = from_canonical_bytes(bytes)?;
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

    /// The strict read takes what the encoder writes and refuses each prohibited encoding the rules
    /// name, the repeated key among them (the organisation fixture holds the same cases signed, for
    /// both apps: org::tests::a_payload_not_in_its_one_form_is_refused_by_name).
    ///
    /// Red first, 2026-12-10: with the round-trip comparison taken out, "unsorted keys is refused"
    /// failed; with only the repeated-key check taken out, "a repeated key already in order is
    /// refused" failed (the round trip keeps both pairs, so it cannot see them), and the signed
    /// fixture's three repeated keys applied (the payload's and the founding's as "Alpha", the event's).
    #[test]
    fn the_strict_read_refuses_every_prohibited_encoding() {
        let good = to_canonical_bytes(&cbor_map(vec![("a", cbor_int(1)), ("bb", cbor_text("x"))])).unwrap();
        assert!(from_canonical_bytes_strict(&good).is_ok(), "what the encoder writes is read");
        let deep = (0..STRICT_MAX_NESTING).fold(cbor_int(1), |v, _| Value::Array(vec![v]));
        assert!(from_canonical_bytes_strict(&to_canonical_bytes(&deep).unwrap()).is_ok(), "{STRICT_MAX_NESTING} arrays deep is read");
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
            assert!(from_canonical_bytes(&bytes).is_ok(), "{what}: the plain decode reads it (so the strict read is what refuses it)");
            assert!(from_canonical_bytes_strict(&bytes).is_err(), "{what} is refused");
        }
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
