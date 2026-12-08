//! Finding words inside text in every writing system the app draws (2026-12-08; gap C12 of
//! docs/design/mobile-pilot.md, "Searching inside direct messages and groups").
//!
//! Direct messages and groups are sealed, so no server can search them: the search runs on the
//! person's own device, over the messages it already holds (gui/pages/chat/local_search.rs). This
//! file is only the matching: plain text in, byte ranges out, no state, no input or output of any
//! kind. The website's copy is `web/shared/text-find.js`; both are held to the same cases,
//! `tests/fixtures/text-find-cases.json`.
//!
//! THE DECISION: a NORMALISED SUBSTRING match, aligned to letters, not ICU word segmentation.
//!
//! - Thai, Lao, Khmer, Burmese, Chinese and Japanese write no spaces between words. A word
//!   segmenter (ICU's, which egui uses for line breaks) splits a lone query and the same letters
//!   inside a sentence differently, because its dictionaries and models read the neighbours, so a
//!   word match misses real matches; and a single Chinese character is a meaningful search that
//!   sits inside a longer word ("猫" in "熊猫"). A substring finds both.
//! - A part of a word is found ("vote" finds "voted"), which is what people expect of a search box.
//! - The website can match exactly the same way with the browser's own `normalize()` and
//!   `toLowerCase()`, where a segmenter would need ICU's dictionaries in the page (each browser has
//!   its own), and the two apps would disagree about what was found.
//!
//! WHAT IS THE SAME LETTER. Each "letter" (a base character with the marks on it, a whole Korean
//! syllable, an emoji with what is joined to it) is folded on its own:
//!
//! 1. compatibility decomposition (NFKD): full-width "Ａ" is "A", half-width "ｶ" is "カ", "ﬁ" is
//!    "fi", and an accent is a mark beside its letter whichever way it was typed;
//! 2. lower case (Unicode's), then the two letters lower case keeps apart: "ß" is "ss", final "ς"
//!    is "σ";
//! 3. ONLY WHEN ACCENTS ARE IGNORED (the person's choice, on by default in the search window):
//!    the marks of the Latin, Greek and Cyrillic accents, Hebrew points and Arabic vowel marks are
//!    dropped, and the letters with a stroke ("đ", "ł", "ø", "ħ", "ŧ", dotless "ı") become their
//!    plain letter. Thai tone marks, Indian vowel signs and the Japanese voiced mark are never
//!    dropped: they make a different letter, not an accented one;
//! 4. recomposition (NFC), so a letter and its kept marks are one again.
//!
//! A match must begin where a letter begins and end where one ends: "cafe" never finds the start
//! of "café" when accents must match, "ไม" never finds the letters of "ไม่" without its tone mark,
//! "하" never finds part of "한". Every word of the query (split on spaces) must be in the text.
//!
//! COST. A text that is all ASCII is lower-cased in one pass and needs no table at all. Otherwise
//! a letter that folding leaves alone (most Chinese, Japanese, Thai, Korean letters) takes two
//! table lookups; only letters that change go through decomposition and recomposition. The
//! measured cost over a 50,000-message store is in local_search.rs.
//!
//! Ungated (plain `str` work), like `text`.

use std::ops::Range;

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::{is_nfkd_quick, IsNormalized, UnicodeNormalization};

/// The joiner that holds two emoji together into one picture ("👩" + ZWJ + "💻").
const ZWJ: char = '\u{200D}';

/// At most this many found places are kept for one text (a one-letter query finds hundreds in a
/// long message; the window shows the first few).
pub const MAX_MARKS: usize = 16;

/// Text folded for searching: its letters folded (see the module docs), and where each letter
/// came from, so a match in the folded text is a byte range in the original.
#[derive(Debug, Default, Clone)]
pub struct Folded {
    /// The folded text.
    pub text: String,
    /// Where each letter's folded form starts in `text`. Empty when the text was all ASCII: then
    /// every byte is a letter and both offsets are the same.
    starts: Vec<u32>,
    /// Where each letter starts in the original text.
    from: Vec<u32>,
    /// The original text's length in bytes.
    original_len: usize,
}

impl Folded {
    /// Whether the original was all ASCII (every byte its own letter, the offsets the same).
    fn plain(&self) -> bool {
        self.starts.is_empty()
    }

    /// Does a letter begin at folded byte `b`?
    fn begins_at(&self, b: usize) -> bool {
        self.plain() || self.starts.binary_search(&(b as u32)).is_ok()
    }

    /// Does a letter end at folded byte `b` (the next begins there, or the text ends)?
    fn ends_at(&self, b: usize) -> bool {
        b == self.text.len() || self.begins_at(b)
    }

    /// The original byte range of the folded range `a..b`, whose ends are letter ends.
    fn original(&self, a: usize, b: usize) -> Range<usize> {
        if self.plain() {
            return a..b;
        }
        // The first letter starting at `a`; the first starting at or after `b` (an empty letter,
        // such as a lone mark dropped with the accents, is left out of the range).
        let first = self.starts.partition_point(|&s| (s as usize) < a);
        let after = self.starts.partition_point(|&s| (s as usize) < b);
        let start = self.from.get(first).map_or(self.original_len, |&o| o as usize);
        let end = self.from.get(after).map_or(self.original_len, |&o| o as usize);
        start..end
    }
}

/// Is `c` a mark that is dropped when accents are ignored? A combining mark (General_Category
/// Mark) in the blocks of the Latin, Greek and Cyrillic accents, the Hebrew points and the Arabic
/// vowel marks. Thai, Indian, Japanese and every other script's marks are not in these blocks:
/// they make a different letter, so they are never dropped. `web/shared/text-find.js`
/// `isAccentMark` is the same list.
fn is_accent_mark(c: char) -> bool {
    let u = c as u32;
    let in_blocks = matches!(u,
        0x0300..=0x036F   // Combining Diacritical Marks
        | 0x1AB0..=0x1AFF // ... Extended
        | 0x1DC0..=0x1DFF // ... Supplement
        | 0x20D0..=0x20FF // ... for Symbols
        | 0xFE20..=0xFE2F // Combining Half Marks
        | 0x0591..=0x05C7 // Hebrew points and cantillation
        | 0x0610..=0x061A // Arabic marks
        | 0x064B..=0x065F // Arabic vowel marks (harakat)
        | 0x0670          // Arabic superscript alef
        | 0x06D6..=0x06ED // Arabic Quranic marks
        | 0x08D3..=0x08FF // Arabic Extended-A marks
    );
    in_blocks && is_combining_mark(c)
}

/// The plain letter of a letter with a stroke, which Unicode does not decompose, when accents are
/// ignored (lower case in, as step 3 comes after lower casing).
fn unstroked(c: char) -> Option<char> {
    Some(match c {
        'đ' => 'd',
        'ł' => 'l',
        'ø' => 'o',
        'ħ' => 'h',
        'ŧ' => 't',
        'ı' => 'i',
        _ => return None,
    })
}

/// Push lower-cased `l` folded (steps 2 and 3) onto `out`.
fn push_folded(l: char, ignore_accents: bool, out: &mut String) {
    match l {
        'ß' => out.push_str("ss"),
        'ς' => out.push('σ'),
        _ if ignore_accents && is_accent_mark(l) => {}
        _ if ignore_accents => out.push(unstroked(l).unwrap_or(l)),
        _ => out.push(l),
    }
}

/// A letter that is one character and that folding leaves as it is, without the tables'
/// decomposition: an ASCII letter (lower-cased), a Korean syllable, or a character with no
/// decomposition and no lower case of its own that none of the folds touches. None when it needs
/// the full fold.
fn simple(c: char, ignore_accents: bool) -> Option<char> {
    if c.is_ascii() {
        return Some(c.to_ascii_lowercase());
    }
    // Hangul syllables: no case, and NFC writes each as itself.
    if ('\u{AC00}'..='\u{D7A3}').contains(&c) {
        return Some(c);
    }
    if matches!(c, 'ß' | 'ς' | 'ẞ') || is_combining_mark(c) {
        return None;
    }
    if ignore_accents && unstroked(c).is_some() {
        return None;
    }
    if is_nfkd_quick(std::iter::once(c)) != IsNormalized::Yes {
        return None;
    }
    let mut lower = c.to_lowercase();
    (lower.len() == 1 && lower.next() == Some(c)).then_some(c)
}

/// Fold one letter (`letter`, a slice of the original) onto `out.text`. `scratch` is reused
/// between letters within one call.
fn fold_letter(letter: &str, ignore_accents: bool, out: &mut String, scratch: &mut String) {
    let mut chars = letter.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if let Some(f) = simple(c, ignore_accents) {
            out.push(f);
            return;
        }
    }
    scratch.clear();
    for d in letter.nfkd() {
        for l in d.to_lowercase() {
            push_folded(l, ignore_accents, scratch);
        }
    }
    out.extend(scratch.nfc());
}

/// Fold `text` for searching (the module docs say how).
pub fn fold(text: &str, ignore_accents: bool) -> Folded {
    if text.is_ascii() {
        return Folded { text: text.to_ascii_lowercase(), starts: Vec::new(), from: Vec::new(), original_len: text.len() };
    }
    let mut out = Folded { text: String::with_capacity(text.len()), starts: Vec::new(), from: Vec::new(), original_len: text.len() };
    let mut scratch = String::new();
    let mut letter_at = 0usize;
    let mut after_joiner = false;
    for (i, c) in text.char_indices() {
        // A new letter starts unless this is a mark on the one before, the joiner, or what the
        // joiner joins on.
        let continues = i > 0 && (is_combining_mark(c) || c == ZWJ || after_joiner);
        if i > 0 && !continues {
            out.starts.push(out.text.len() as u32);
            out.from.push(letter_at as u32);
            fold_letter(&text[letter_at..i], ignore_accents, &mut out.text, &mut scratch);
            letter_at = i;
        }
        after_joiner = c == ZWJ;
    }
    if !text.is_empty() {
        out.starts.push(out.text.len() as u32);
        out.from.push(letter_at as u32);
        fold_letter(&text[letter_at..], ignore_accents, &mut out.text, &mut scratch);
    }
    out
}

/// Every place `term` (already folded) is found in `folded`, beginning and ending where letters
/// do, as folded byte ranges, at most `MAX_MARKS`.
fn places(folded: &Folded, term: &str, into: &mut Vec<Range<usize>>) -> bool {
    let mut found = false;
    let mut from = 0usize;
    let hay = folded.text.as_str();
    while let Some(p) = hay.get(from..).and_then(|rest| rest.find(term)) {
        let a = from + p;
        let b = a + term.len();
        if folded.begins_at(a) && folded.ends_at(b) {
            found = true;
            if into.len() < MAX_MARKS {
                into.push(folded.original(a, b));
            }
            from = b;
        } else {
            // Not on a letter's edges: look again from the next character.
            from = a + hay.get(a..).and_then(|s| s.chars().next()).map_or(1, char::len_utf8);
        }
    }
    found
}

/// A query, its words folded once, ready to try against many texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    terms: Vec<String>,
    ignore_accents: bool,
}

impl Query {
    /// The query `words` (split on spaces; every word must be found). None when it has no words.
    pub fn new(words: &str, ignore_accents: bool) -> Option<Query> {
        let mut terms: Vec<String> = Vec::new();
        for w in words.split_whitespace() {
            let f = fold(w, ignore_accents).text;
            if !f.is_empty() && !terms.contains(&f) {
                terms.push(f);
            }
        }
        (!terms.is_empty()).then_some(Query { terms, ignore_accents })
    }

    /// Where the query is found in `text`, as sorted byte ranges of `text` (touching ones joined),
    /// or None unless every word of the query is in it.
    pub fn find(&self, text: &str) -> Option<Vec<Range<usize>>> {
        let folded = fold(text, self.ignore_accents);
        let mut marks = Vec::new();
        for term in &self.terms {
            if !places(&folded, term, &mut marks) {
                return None;
            }
        }
        marks.sort_by_key(|r| (r.start, r.end));
        let mut joined: Vec<Range<usize>> = Vec::with_capacity(marks.len());
        for r in marks {
            match joined.last_mut() {
                Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
                _ => joined.push(r),
            }
        }
        Some(joined)
    }
}

/// A found message's words in context: a short piece of it around the first place found, on one
/// line, and the found places within that piece.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Snippet {
    pub text: String,
    /// Byte ranges of `text`.
    pub marks: Vec<Range<usize>>,
}

/// The ellipsis written where a snippet cuts the text.
const CUT: &str = "…";

/// The words around the first of `marks` in `text`: up to `before` characters before it and
/// `width` characters in all, line breaks as spaces, "…" where the text was cut.
pub fn snippet(text: &str, marks: &[Range<usize>], before: usize, width: usize) -> Snippet {
    let first = marks.first().map_or(0, |r| r.start);
    // Character starts, to cut on characters only.
    let starts: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    let at = starts.partition_point(|&s| s < first);
    let begin_char = at.saturating_sub(before);
    let end_char = (begin_char + width).min(starts.len());
    let begin = starts.get(begin_char).copied().unwrap_or(text.len());
    let end = starts.get(end_char).copied().unwrap_or(text.len());
    let mut out = String::with_capacity(end - begin + 2 * CUT.len());
    let lead = if begin > 0 { CUT } else { "" };
    out.push_str(lead);
    // `begin..end` are character starts (or the end), so this slice never splits a character.
    for c in text.get(begin..end).unwrap_or("").chars() {
        out.push(if c == '\n' || c == '\r' || c == '\t' { ' ' } else { c });
    }
    if end < text.len() {
        out.push_str(CUT);
    }
    let shift = lead.len();
    let marks = marks
        .iter()
        .filter(|r| r.end > begin && r.start < end)
        .map(|r| (r.start.max(begin) - begin + shift)..(r.end.min(end) - begin + shift))
        .collect();
    Snippet { text: out, marks }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parts of `text` the query finds, as strings.
    fn found(query: &str, text: &str, ignore_accents: bool) -> Option<Vec<String>> {
        let q = Query::new(query, ignore_accents)?;
        q.find(text).map(|marks| marks.iter().map(|r| text[r.clone()].to_string()).collect())
    }

    /// EVERY CASE BOTH APPS SHARE (tests/fixtures/text-find-cases.json; the website's
    /// scripts/tests/text-find-web.test.js runs the same file): every writing system the app draws,
    /// accents ignored and kept, a match never splitting a letter from its marks. Seen red
    /// 2026-12-08 with the letter edges unchecked in `places`: "Thai: a match never cuts a letter
    /// from its tone mark" found "ไม่" and "an emoji joined to another is not found alone" found
    /// "👩‍💻" (2 cases wrong; the website's copy failed the same two).
    #[test]
    fn every_shared_case_matches_as_the_website_does() {
        let raw = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/text-find-cases.json"));
        let file: serde_json::Value = serde_json::from_str(raw).expect("the cases parse");
        let cases = file["cases"].as_array().expect("cases");
        assert!(cases.len() >= 30, "the shared cases are all there");
        let mut wrong = Vec::new();
        for case in cases {
            let query = case["query"].as_str().unwrap();
            let text = case["text"].as_str().unwrap();
            let ignore = case["ignore_accents"].as_bool().unwrap();
            let want: Option<Vec<String>> = case["found"].as_array().map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect());
            let got = found(query, text, ignore);
            if got != want {
                wrong.push(format!("{}: {query:?} in {text:?} (accents ignored: {ignore}) found {got:?}, wanted {want:?}", case["why"]));
            }
        }
        assert!(wrong.is_empty(), "{} case(s) wrong:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// The folded text of plain ASCII is its lower case, with no table; a long text's ranges map
    /// back onto its own bytes.
    #[test]
    fn ascii_folds_to_lower_case_with_no_table() {
        let f = fold("Meet At The WELL", true);
        assert_eq!(f.text, "meet at the well");
        assert!(f.plain());
        assert_eq!(found("well", "Meet At The WELL", true), Some(vec!["WELL".to_string()]));
    }

    /// A SNIPPET CUTS ON CHARACTERS, NEVER INSIDE ONE, and keeps the found places on the found
    /// words: a long Thai line cut around its match, the marks still on "ภาษา", "…" at both ends.
    /// Seen red 2026-12-08 with the marks left unshifted by the leading "…": the mark read "กภาษ".
    #[test]
    fn a_snippet_cuts_on_characters_and_keeps_the_marks_on_the_words() {
        let text = format!("{}ภาษาไทย{}", "ก".repeat(80), "ข".repeat(80));
        let q = Query::new("ภาษา", true).unwrap();
        let marks = q.find(&text).unwrap();
        let s = snippet(&text, &marks, 10, 40);
        assert!(s.text.starts_with(CUT) && s.text.ends_with(CUT), "cut at both ends: {}", s.text);
        assert_eq!(s.marks.len(), 1);
        assert_eq!(&s.text[s.marks[0].clone()], "ภาษา");
        // A line break becomes a space, so the snippet is one line.
        let s = snippet("first line\nthe well", &Query::new("well", true).unwrap().find("first line\nthe well").unwrap(), 30, 100);
        assert_eq!(s.text, "first line the well");
        assert_eq!(&s.text[s.marks[0].clone()], "well");
    }

    /// A one-letter query in a long text keeps at most MAX_MARKS places.
    #[test]
    fn a_long_text_keeps_at_most_the_mark_limit() {
        let text = "a ".repeat(500);
        let marks = Query::new("a", true).unwrap().find(&text).unwrap();
        assert_eq!(marks.len(), MAX_MARKS);
    }
}
