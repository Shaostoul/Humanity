//! A person's whole key goes over a connection once, and after that a number stands for it (2026-12-26,
//! docs/design/flood-defense.md section 23).
//!
//! A key is 3,904 letters of hex, and every chat line named its writer by it: a line of ten words was 4 KB to each person
//! there, 4 MB to a thousand of them, and movement waited behind it.
//!
//! It is done to the text of a message on its way out and undone where it comes in, so no message and nothing that reads one
//! knows of it. The first time: MARK, a number, `=`, the key, MARK. After that: MARK, the number, MARK. [`MARK`] is a control
//! character, which JSON never holds as it is (it is written `\u0001` there), so nothing a person writes can be taken for one.
//!
//! An app asks for it as it signs in (`identify`, `keys_once: true`): a small program that does not gets every key whole. The
//! website's side is web/shared/keys-once.js; both are held to tests/keys_once.json.

use std::collections::HashMap;

use crate::did::{fingerprint_of, Fingerprint};

pub const MARK: char = '\u{1}';
/// The letters of a key (Dilithium3, 1,952 bytes, in hex).
pub const LETTERS: usize = 3_904;
/// So many keys get a number on one connection; the rest go whole, each time.
pub const MOST: usize = 2_000;

/// What one connection has been sent.
#[derive(Debug, Default)]
pub struct Sent(HashMap<Fingerprint, usize>);

impl Sent {
    /// `text` as it goes out. None: there is no key in it, so it goes as it is.
    pub fn shorter(&mut self, text: &str) -> Option<String> {
        let mut out = String::new();
        let mut done = 0;
        for (from, to) in keys_in(text) {
            let key = &text[from..to];
            let next = self.0.len();
            let id = fingerprint_of(key.as_bytes()); // (Of its letters: this is nobody's id, only quick to look up.)
            let (nth, first) = match self.0.get(&id) {
                Some(n) => (*n, false),
                None if next < MOST => (next, true),
                None => continue,
            };
            out.push_str(&text[done..from]);
            out.push(MARK);
            out.push_str(&nth.to_string());
            if first {
                self.0.insert(id, nth);
                out.push('=');
                out.push_str(key);
            }
            out.push(MARK);
            done = to;
        }
        (done > 0).then(|| out + &text[done..])
    }
}

/// Where the keys in `text` begin and end: just so many letters of hex with something else on both sides. (It looks at one
/// letter in 3,904, and reads on only where that may be one of a key's.)
fn keys_in(text: &str) -> Vec<(usize, usize)> {
    let t = text.as_bytes();
    let hex = |i: usize| matches!(t[i], b'0'..=b'9' | b'a'..=b'f');
    let mut found = Vec::new();
    let mut at = LETTERS - 1;
    while at < t.len() {
        if !hex(at) {
            at += LETTERS;
            continue;
        }
        let from = (0..at).rev().find(|i| !hex(*i)).map_or(0, |i| i + 1);
        let to = (at..t.len()).find(|i| !hex(*i)).unwrap_or(t.len());
        if to - from == LETTERS {
            found.push((from, to));
        }
        at = to + LETTERS;
    }
    found
}

/// The keys one connection has brought.
#[derive(Debug, Default)]
pub struct Brought(Vec<String>);

impl Brought {
    /// `text` as it was before [`Sent::shorter`]. None: it names a number that never came with a key, so nobody can say whose
    /// message it is, and it is not to be read.
    pub fn whole(&mut self, text: String) -> Option<String> {
        if !text.contains(MARK) {
            return Some(text);
        }
        let mut out = String::with_capacity(text.len() + LETTERS);
        for (i, part) in text.split(MARK).enumerate() {
            if i % 2 == 0 {
                out.push_str(part);
                continue;
            }
            let (nth, key) = part.split_once('=').map_or((part, None), |(n, key)| (n, Some(key)));
            let nth: usize = nth.parse().ok()?;
            if let Some(key) = key {
                if nth != self.0.len() || nth >= MOST {
                    return None;
                }
                self.0.push(key.to_string());
            }
            out.push_str(self.0.get(nth)?);
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::text::prefix;

    fn key(of: char) -> String {
        format!("{of}0").repeat(LETTERS / 2)
    }

    /// BOTH APPS READ WHAT THE SERVER WRITES: each pair of the file, as it was and as it goes out, one after the other on one
    /// connection (web/shared/keys-once.js is held to the same file).
    #[test]
    fn a_key_goes_whole_once_and_as_a_number_after_that() {
        let pairs: Vec<[String; 2]> = serde_json::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/crates/humanity-protocol/tests/keys_once.json"))).unwrap();
        let filled = |s: &str| s.replace("<A>", &key('a')).replace("<B>", &key('b'));
        let (mut sent, mut brought) = (Sent::default(), Brought::default());
        for [plain, wire] in &pairs {
            let (plain, wire) = (filled(plain), filled(wire));
            assert!(sent.shorter(&plain).unwrap_or(plain.clone()) == wire, "goes out otherwise: {}", prefix(&plain, 60));
            assert!(brought.whole(wire).as_ref() == Some(&plain), "comes in otherwise: {}", prefix(&plain, 60));
        }
    }

    /// NOBODY CAN WRITE ONE: what a person says goes through JSON, which writes the mark out in letters.
    #[test]
    fn what_a_person_writes_is_never_taken_for_a_number() {
        let (mut sent, mut brought) = (Sent::default(), Brought::default());
        brought.whole(sent.shorter(&serde_json::json!({ "from": key('a') }).to_string()).unwrap()).unwrap();
        let says = serde_json::json!({ "from": key('b'), "content": format!("{MARK}0{MARK} {MARK}1={}{MARK}", "c".repeat(9)) }).to_string();
        let wire = sent.shorter(&says).unwrap();
        assert_eq!(wire.matches(MARK).count(), 2, "only the writer's own key is marked");
        assert!(brought.whole(wire) == Some(says));
    }

    /// A NUMBER THAT NEVER CAME WITH A KEY IS NOBODY, and a key cannot take the place of another.
    #[test]
    fn a_number_nobody_has_is_not_read() {
        let mut brought = Brought::default();
        assert_eq!(brought.whole(format!("{{\"from\":\"{MARK}0{MARK}\"}}")), None);
        assert!(brought.whole(format!("\"{MARK}0={}{MARK}\"", key('a'))).is_some());
        assert_eq!(brought.whole(format!("\"{MARK}0={}{MARK}\"", key('b'))), None, "another key for the same number");
        assert!(brought.whole(format!("\"{MARK}0{MARK}\"")) == Some(format!("\"{}\"", key('a'))));
    }

    /// Only so many are kept for one connection, and nothing that is no key is touched.
    #[test]
    fn the_rest_go_whole() {
        let mut sent = Sent::default();
        for n in 0..MOST {
            assert!(sent.shorter(&format!("\"{n:0>LETTERS$}\"")).is_some());
        }
        assert_eq!(sent.shorter(&format!("\"{}\"", key('a'))), None);
        assert!(sent.shorter(&format!("\"{:0>LETTERS$}\"", 7)).is_some_and(|t| t.len() < 10));
        for no_key in ["f".repeat(LETTERS + 1), "f".repeat(LETTERS - 1), "F".repeat(LETTERS), "é".repeat(LETTERS), String::new()] {
            assert_eq!(Sent::default().shorter(&no_key), None);
        }
    }
}
