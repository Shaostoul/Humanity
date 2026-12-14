//! Strict JSON (BUG-517, 2026-12-13): the one way both apps read a signed JSON text they hold
//! whole, so the same bytes give the same answer on the desktop, on the website and on a relay.
//!
//! WHY. A signature covers words built from a JSON text's fields, so two readers that take the text
//! differently check a signature over different words, or one takes what the other refuses. The
//! website's `JSON.parse` keeps the last of two repeated keys, reads `1.0` as `1`, takes an escaped
//! lone surrogate and nests as deep as its stack; serde_json refuses the surrogate and a number past
//! a double's range, stops at 128 levels, and a field read with `as_u64` is nothing for `1.0`. So
//! each format whose text an app holds whole (a DM's envelope and its signed inner part, a task note)
//! is read through [`parse`], twinned by `web/shared/strict-json.js` `parse`, and both are held to
//! the shared fixtures `scripts/tests/fixtures/*-strict-v1.json`.
//!
//! THE RULE (both apps): a JSON text as RFC 8259 writes it, and in it
//! - no object names the same key twice, at any depth;
//! - every number is a whole number written as one (`0`, `17`, `-3`: no fraction, no exponent, not
//!   `-0`) from -(2^53 - 1) to 2^53 - 1, so every app holds it exactly;
//! - every string is Unicode (an escaped surrogate that is not half of a pair is refused, as
//!   serde_json already refuses it);
//! - at most [`MAX_NESTING`] arrays and objects sit inside one another.
//!
//! A text read from a carrier the app has already parsed (a key card inside a relay frame) cannot
//! be read here: the website's carrier went through `JSON.parse`, which cannot tell `1.0` from `1`.
//! Such a reader takes [`whole_number`] for its numbers, the rule BUG-516 took for an organisation
//! object's carried fields, and every signed object's JSON form since BUG-517's CBOR half (object.rs
//! `object_from_json`, which replaced org.rs `json_uint` with it).

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};

/// The largest whole number every app holds exactly: 2^53 - 1 (JavaScript's
/// `Number.MAX_SAFE_INTEGER`). A number past it is refused, never rounded.
pub const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// The most arrays and objects a strict text may nest. Ours, the same in both apps: serde_json stops
/// at 128 and the website's reader at its stack, so a limit of either reader's own would differ.
/// The deepest format read here nests four (a task note: the note, its list, a record, its labels).
pub const MAX_NESTING: usize = 16;

/// `text` read by the rule above, or why not (for a log: every caller's refusal is one word).
pub fn parse(text: &str) -> Result<Value, String> {
    let mut de = serde_json::Deserializer::from_str(text);
    let value = Level(0).deserialize(&mut de).map_err(|e| e.to_string())?;
    de.end().map_err(|e| e.to_string())?;
    Ok(value)
}

/// One value at `.0` arrays and objects deep.
struct Level(usize);

impl<'de> DeserializeSeed<'de> for Level {
    type Value = Value;

    fn deserialize<D: de::Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Level {
    type Value = Value;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("strict JSON")
    }

    fn visit_bool<E: de::Error>(self, b: bool) -> Result<Value, E> {
        Ok(Value::Bool(b))
    }

    fn visit_u64<E: de::Error>(self, n: u64) -> Result<Value, E> {
        if n > MAX_SAFE_INTEGER {
            return Err(E::custom("a number past 2^53 - 1"));
        }
        Ok(Value::from(n))
    }

    fn visit_i64<E: de::Error>(self, n: i64) -> Result<Value, E> {
        if n < -(MAX_SAFE_INTEGER as i64) {
            return Err(E::custom("a number past -(2^53 - 1)"));
        }
        Ok(Value::from(n))
    }

    /// serde_json hands a number here exactly when its text has a fraction or an exponent, is `-0`,
    /// or is a whole number past 64 bits: none is one of ours.
    fn visit_f64<E: de::Error>(self, _: f64) -> Result<Value, E> {
        Err(E::custom("a number written with a fraction or an exponent, or -0"))
    }

    fn visit_str<E: de::Error>(self, s: &str) -> Result<Value, E> {
        Ok(Value::String(s.to_owned()))
    }

    fn visit_string<E: de::Error>(self, s: String) -> Result<Value, E> {
        Ok(Value::String(s))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let level = self.0 + 1;
        if level > MAX_NESTING {
            return Err(de::Error::custom("nested too deep"));
        }
        let mut items = Vec::new();
        while let Some(item) = seq.next_element_seed(Level(level))? {
            items.push(item);
        }
        Ok(Value::Array(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let level = self.0 + 1;
        if level > MAX_NESTING {
            return Err(de::Error::custom("nested too deep"));
        }
        let mut fields = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if fields.contains_key(&key) {
                return Err(de::Error::custom("a key named twice"));
            }
            let value = map.next_value_seed(Level(level))?;
            fields.insert(key, value);
        }
        Ok(Value::Object(fields))
    }
}

/// Does the object `v` hold every field of `required`, and no field outside `required` and
/// `optional`. False for anything that is not an object.
pub fn exact_fields(v: &Value, required: &[&str], optional: &[&str]) -> bool {
    let Some(obj) = v.as_object() else { return false };
    required.iter().all(|k| obj.contains_key(*k)) && obj.keys().all(|k| required.contains(&k.as_str()) || optional.contains(&k.as_str()))
}

/// `v` as a whole number from 0 to 2^53 - 1 when the text it came from wrote one (what [`parse`]
/// keeps), or None.
pub fn uint(v: &Value) -> Option<u64> {
    v.as_u64().filter(|n| *n <= MAX_SAFE_INTEGER)
}

/// A JSON number from a carrier the app parsed before it reached this reader, read as a whole
/// number from 0 to 2^53 - 1 however it is written (`1760000000000`, `1760000000000.0`, `1.76e12`),
/// or None. The website reads such a carrier with `JSON.parse`, where `1.0` IS `1`, so the desktop
/// takes it so too and the two agree (the rule of BUG-516, which org.rs `json_uint` held before
/// object.rs `object_from_json` read with this). Only for a value
/// whose text the reader never held: a text held whole goes through [`parse`], which refuses `1.0`.
pub fn whole_number(v: &Value) -> Option<u64> {
    if let Some(n) = v.as_u64() {
        return (n <= MAX_SAFE_INTEGER).then_some(n);
    }
    let f = v.as_f64()?;
    (f >= 0.0 && f <= MAX_SAFE_INTEGER as f64 && f.fract() == 0.0).then_some(f as u64)
}

/// `text` as the bytes it is the standard base64 of, only when it is their one spelling: padded,
/// nothing but the alphabet, nothing in the unused bits, so encoding the bytes again gives `text`.
/// The website's `canonicalB64` is its twin.
pub fn canonical_b64(text: &str) -> Option<Vec<u8>> {
    let bytes = B64.decode(text).ok()?;
    (B64.encode(&bytes) == text).then_some(bytes)
}

/// Is `text` bytes in lowercase hex: not empty, an even length, nothing but `0-9a-f`. A key's one
/// spelling, so the words signed over it cannot be spelled two ways.
pub fn is_lower_hex(text: &str) -> bool {
    !text.is_empty() && text.len() % 2 == 0 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
#[path = "strict_json_tests.rs"]
mod tests;
