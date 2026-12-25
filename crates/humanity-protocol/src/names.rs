//! What a person's name on a server may be made of, in any alphabet, and when two names are the same
//! or look it (2026-12-22, docs/design/names.md). One rule for the server, the desktop app and the
//! website, whose twin is web/shared/names.js; both are held to scripts/tests/fixtures/names-v1.json.
//!
//! A name uses one alphabet, as Unicode's UTS #39 counts it, so no one passes as somebody else with
//! letters that only look the same. Until now a name was A to Z, for that reason. What a name SAYS is
//! never checked (a standing decision). The tables are the `unicode-security` crate's
//! (docs/reference/research/2026-12-22-names-in-any-alphabet/).

use std::collections::HashSet;
use std::ops::Range;
use std::sync::LazyLock;

use unicode_general_category::{get_general_category, GeneralCategory as Gc};
use unicode_normalization::UnicodeNormalization;
use unicode_script::{Script, UnicodeScript};
use unicode_security::MixedScript;

/// The most letters a name holds: a letter and the marks on it count as one, as a person counts.
pub const LETTERS_MAX: usize = 24;
/// The most bytes a name takes: 24 letters of any alphabet, with a mark on most of them.
pub const BYTES_MAX: usize = 160;
/// The most marks above and below one letter (UTS #39, 5.4): more is a scribble over other lines.
const MARKS_IN_A_ROW_MAX: usize = 4;
/// The most mentions read in one text, so a line of nothing but `@` costs a server little.
const MENTIONS_MAX: usize = 50;

/// Why a name is refused by the name alone. Whether somebody else holds it, or one that looks like
/// it ([`looks`]), only the server that keeps the list can say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Too long, empty, or holding something that is no letter, digit, `-` or `_`.
    Form,
    /// Letters of two alphabets, or digits of two number systems.
    Mixed,
    /// The app's or the server's own name, or one that looks like it.
    Reserved,
}

impl Refusal {
    /// The word a `my_name` frame carries, whose sentence is `names.refused.<word>`.
    pub fn word(self) -> &'static str {
        match self {
            Refusal::Form => "form",
            Refusal::Mixed => "mixed",
            Refusal::Reserved => "reserved",
        }
    }
}

/// The names that belong to the app's own voice and the server's: a member named "System" wrote
/// lines that looked like the app's own (2026-11-21). Nobody may take one, or a name that looks like
/// one ([`reserved`]). In English, then what the app calls the system, the server and its lines in
/// each language it speaks (a test reads those words from data/i18n). web/shared/names.js holds the
/// same list.
pub const RESERVED: &[&str] = &[
    "System", "HumanityOS", "HumanityOSApp", "Humanity", "UnitedHumanity", "FromThisServer", "ThisServer", "Server", "App",
    "Sistema", "Servidor", "EsteServidor", "DeEsteServidor", "Système", "Serveur", "システム", "サーバー", "系统", "服务器", "这个服务器", "来自这个服务器", "应用",
    // Traditional Chinese, which readers of the Simplified words read as easily.
    "系統", "伺服器", "服務器", "這個服務器", "來自這個服務器", "應用",
];

fn is_letter(c: char) -> bool {
    // Nl: 〇, the zero of a Chinese year, is a "letter number" to Unicode and a character like any other.
    use Gc::*;
    matches!(get_general_category(c), UppercaseLetter | LowercaseLetter | TitlecaseLetter | ModifierLetter | OtherLetter | LetterNumber)
}

fn is_mark(c: char) -> bool {
    matches!(get_general_category(c), Gc::NonspacingMark | Gc::SpacingMark)
}

fn is_digit(c: char) -> bool {
    get_general_category(c) == Gc::DecimalNumber
}

/// The zero of the number system digit `c` belongs to. Unicode keeps each system's ten digits in
/// order, and one system may start right after another.
fn zero_of(c: char) -> u32 {
    let first = (0..=c as u32).rev().take_while(|n| char::from_u32(*n).is_some_and(is_digit)).last().unwrap_or(c as u32);
    c as u32 - (c as u32 - first) % 10
}

/// Whether nobody sees `c`: a direction mark, a joiner, a filler. The lookalike comparison throws
/// away exactly the letters and marks Unicode says to draw nothing for.
pub(crate) fn is_invisible(c: char) -> bool {
    get_general_category(c) == Gc::Format || unicode_security::skeleton(c.encode_utf8(&mut [0; 4])).next().is_none()
}

/// Whether `c` is a quotation mark or looks like one, so words quoted from a stranger have it made
/// plain (the app's own voice, src/gui/state_types/app_voice.rs, and what a coin calls itself, coin_facts): every
/// character of Unicode general categories Pi and Pf and of the Quotation_Mark property, and the
/// lookalikes (accents, primes, modifier-letter apostrophes, the Hebrew geresh and gershayim, the
/// heavy ornaments, the ditto mark, the saltillo), closed under Unicode normalization (U+0374,
/// U+1FEF and U+1FFD are canonical twins of members: the round-10 critic). Round 9 caught six marks, and the ninth review
/// closed a quotation with U+FF02, U+201F, U+2033, U+301E and U+275E. Exactly the set in
/// scripts/tests/fixtures/quote-marks.json, which the website's web/chat/app.js `APP_QUOTE_LIKE`
/// also matches (both checked against it).
pub fn quote_like(c: char) -> bool {
    matches!(
        c,
        '"' | '\'' | '`' | '\u{A8}' | '\u{AB}' | '\u{B4}' | '\u{BB}'
            | '\u{2B9}'..='\u{2BD}' | '\u{2C8}' | '\u{2DD}' | '\u{2EE}' | '\u{2F6}' | '\u{374}' | '\u{5F3}' | '\u{5F4}'
            | '\u{1FEF}' | '\u{1FFD}'
            | '\u{2018}'..='\u{201F}' | '\u{2032}'..='\u{2037}' | '\u{2039}' | '\u{203A}' | '\u{2057}'
            | '\u{275B}'..='\u{2760}' | '\u{2E02}'..='\u{2E05}' | '\u{2E09}' | '\u{2E0A}' | '\u{2E0C}' | '\u{2E0D}'
            | '\u{2E1C}' | '\u{2E1D}' | '\u{2E20}' | '\u{2E21}' | '\u{2E42}' | '\u{3003}' | '\u{300C}'..='\u{300F}'
            | '\u{301D}'..='\u{301F}' | '\u{A78B}' | '\u{A78C}' | '\u{FE41}'..='\u{FE44}' | '\u{FF02}' | '\u{FF07}'
            | '\u{FF40}' | '\u{FF62}' | '\u{FF63}' | '\u{1F676}'..='\u{1F678}'
    )
}

/// The strokes that only stretch a word along its line, in Arabic (tatweel) and N'Ko.
fn is_stretch(c: char) -> bool {
    matches!(c, '\u{0640}' | '\u{07FA}')
}

/// Whether `c` may stand in a name at all.
fn is_part(c: char) -> bool {
    c == '-' || c == '_' || ((is_letter(c) || is_mark(c) || is_digit(c)) && !is_invisible(c) && !is_stretch(c))
}

/// The one written form of a text that can be typed in several: Unicode's NFKC, with the Thai and
/// Lao vowel "am", which it takes apart, put back together as everybody writes it.
fn settled(s: &str) -> String {
    s.nfkc().collect::<String>().replace("\u{0E4D}\u{0E32}", "\u{0E33}").replace("\u{0ECD}\u{0EB2}", "\u{0EB3}")
}

/// A typed name as it would be kept: the spaces round it gone and those inside it dashes, what
/// nobody sees dropped (text copied from an Arabic or Hebrew page is full of it), in its settled form.
pub fn tidy(typed: &str) -> String {
    let seen: String = settled(typed).chars().filter(|&c| !is_invisible(c) && !is_stretch(c)).collect();
    settled(&seen.split_whitespace().collect::<Vec<_>>().join("-"))
}

/// Whether `name`, as kept, is one a person may go by, for what the name itself can say.
pub fn check(name: &str) -> Result<(), Refusal> {
    let chars: Vec<char> = name.chars().collect();
    let letters = chars.iter().filter(|c| !is_mark(**c)).count();
    if !(1..=LETTERS_MAX).contains(&letters) || name.len() > BYTES_MAX || !chars.iter().all(|c| is_part(*c)) || tidy(name) != name || !marks_in_reason(&chars) {
        return Err(Refusal::Form);
    }
    let mut zeros = chars.iter().filter(|c| is_digit(**c)).map(|c| zero_of(*c));
    let first = zeros.next();
    if !name.is_single_script() || zeros.any(|z| Some(z) != first) {
        return Err(Refusal::Mixed);
    }
    if reserved(name) {
        return Err(Refusal::Reserved);
    }
    Ok(())
}

/// No mark first (it would sit on the `@` before it), none twice in a row, and no pile of them.
fn marks_in_reason(chars: &[char]) -> bool {
    let twice = chars.windows(2).any(|w| w[0] == w[1] && is_mark(w[0]));
    let pile = chars.windows(MARKS_IN_A_ROW_MAX + 1).any(|w| w.iter().all(|c| get_general_category(*c) == Gc::NonspacingMark));
    chars.first().is_some_and(|c| !is_mark(*c)) && !twice && !pile
}

/// Whether `name` is one of [`RESERVED`], in any capitals, through any letters that look the same.
pub fn reserved(name: &str) -> bool {
    static KEYS: LazyLock<HashSet<String>> = LazyLock::new(|| RESERVED.iter().map(|r| reserved_key(r)).collect());
    KEYS.contains(&reserved_key(name)) || KEYS.contains(&reserved_key(&folded(name)))
}

/// A name as the reserved-name check compares it, looser than [`looks`]: accents, `-` and `_` gone,
/// and the digits read as the letter they imitate ("Sy5tem", "Hurnanity0S").
fn reserved_key(name: &str) -> String {
    name.nfd().flat_map(reserved_letter).collect::<String>().replace("rn", "m")
}

/// What one letter of a name is to [`reserved_key`]. The website reads its answers for the letters
/// that matter from a list written out of this (`the_websites_lookalikes_are_these`).
fn reserved_letter(c: char) -> Vec<char> {
    if c == '-' || c == '_' {
        return Vec::new();
    }
    unicode_security::skeleton(c.encode_utf8(&mut [0; 4]))
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            '0' => 'o',
            '1' | 'i' => 'l',
            '2' => 'z',
            '3' => 'e',
            '4' => 'a',
            '5' => 's',
            '6' | '9' => 'g',
            '7' => 't',
            '8' => 'b',
            other => other,
        })
        .collect()
}

/// `name` in one spelling of its capitals, in every alphabet that has them: two names are the same
/// when their folded forms are equal ("Ада" and "АДА"). Going up and down again brings together the
/// small letters that share a capital (σ and ς), and a Turkish İ meets the i it is typed as.
pub fn folded(name: &str) -> String {
    if name.is_ascii() {
        return name.to_ascii_lowercase();
    }
    settled(&settled(name).to_uppercase().to_lowercase()).replace('ς', "σ").replace("i\u{0307}", "i")
}

/// Whether `a` and `b` are the same name, in any capitals.
pub fn same(a: &str, b: &str) -> bool {
    folded(a) == folded(b)
}

/// What `name` looks like: as written, and in small letters. Two names nobody could tell apart share
/// a look ([`alike`]), and the same name in other capitals always shares the second one, so a server
/// that keeps both beside each name finds either with one question. Only for comparing: never shown,
/// and another version of Unicode's table may give others.
///
/// Accents are left out of a look ("José" beside "Jose"; an ø or a ł is its letter with a stroke): a
/// name one accent away from somebody's is how to be taken for them. Only in Latin, Greek and
/// Cyrillic: in Hindi, Thai, Arabic or Hebrew the marks are part of the word.
pub fn looks(name: &str) -> [String; 2] {
    use Script::*;
    let accents = name.chars().all(|c| matches!(c.script(), Latin | Greek | Cyrillic | Common | Inherited));
    let seen = |c: &char| !(accents && unicode_normalization::char::is_combining_mark(*c));
    let look = |s: &str| folded(&unicode_security::skeleton(s).filter(seen).collect::<String>());
    [look(name), look(&folded(name))]
}

/// Whether `a` could be taken for `b`: some look of one is some look of the other.
pub fn alike(a: &str, b: &str) -> bool {
    let (a, b) = (looks(a), looks(b));
    a.iter().any(|l| b.contains(l))
}

/// Whether the languages written with `c` put no spaces between words, so what follows a name may
/// stand right after it.
fn is_unspaced(c: char) -> bool {
    use Script::*;
    let scripts = c.script_extension();
    !scripts.is_common() && !scripts.is_inherited() && [Han, Hiragana, Katakana, Bopomofo, Thai, Lao, Khmer, Myanmar, Tibetan].iter().any(|s| scripts.contains_script(*s))
}

/// The people `text` calls on, in order: where each `@name` stands (the `@` with it) and the name as
/// typed. `known` says whether somebody goes by a name, given folded ([`folded`]).
///
/// A name runs to the first character no name holds. Where a language writes no spaces it may end
/// sooner, and the longest name somebody goes by is the one meant: "@小明你好" calls on 小明. An `@`
/// after a letter is an address (ada@example.org), except after such a language's.
pub fn mentions<'a>(text: &'a str, mut known: impl FnMut(&str) -> bool) -> Vec<(Range<usize>, &'a str)> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let byte = |i: usize| chars.get(i).map_or(text.len(), |c| c.0);
    let word = |c: char| is_letter(c) || is_mark(c) || is_digit(c);
    let mut found = Vec::new();
    let (mut i, mut read) = (0, 0);
    while i < chars.len() && read < MENTIONS_MAX {
        let address = i > 0 && word(chars[i - 1].1) && !is_unspaced(chars[i - 1].1);
        if chars[i].1 != '@' || address {
            i += 1;
            continue;
        }
        read += 1;
        let start = i + 1;
        // Where the name may end, in reading order, while it is no longer than a name.
        let (mut end, mut letters, mut ends) = (start, 0, Vec::new());
        while let Some(&(_, c)) = chars.get(end).filter(|c| is_part(c.1)) {
            letters += usize::from(!is_mark(c));
            if letters > LETTERS_MAX {
                break;
            }
            end += 1;
            let next = chars.get(end).map(|c| c.1).filter(|c| is_part(*c));
            let over = next.is_none() || chars[end..].iter().map(|c| c.1).take_while(|c| is_part(*c)).all(|c| c == '-' || c == '_');
            let unspaced = next.is_some_and(|n| !is_mark(n) && (is_unspaced(c) || is_unspaced(n)));
            if over || unspaced {
                ends.push(end);
            }
        }
        let name = ends.into_iter().rev().find(|&e| known(&folded(&text[byte(start)..byte(e)])));
        if let Some(e) = name {
            found.push((byte(i)..byte(e), &text[byte(start)..byte(e)]));
        }
        i = name.unwrap_or(start);
    }
    found
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
