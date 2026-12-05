//! The scrubber: what is taken out of the app's log before a copy of it leaves this device
//! ("Send my log", 2026-12-03). A pure function of the text, so its tests (scrub_tests.rs) can hand
//! it one line per kind of secret and assert none survives.
//!
//! WHY SO BLUNT. The log is written by every part of the app and by the libraries under it, so
//! nothing here can know what a line means. Each rule goes by the SHAPE of what it removes, and
//! where a rule has to guess it guesses towards removing: a helper who loses a file hash or a
//! world seed has lost little; a person whose passphrase left the device has lost everything.
//!
//! What is taken out, in the order the rules run (`scrub_line`):
//! 1. `token=` and `ticket=` values in an address: rule 4 takes them, to the same "(hidden)" that
//!    image_cache.rs `hide_token` writes into the upload path's error words before they are logged.
//!    (`hide_token` itself is not called here: run over its own output it adds a bracket, and
//!    scrubbing a scrubbed line must change nothing.)
//! 2. What follows "Bearer".
//! 3. A passphrase, password, PIN, phrase, Authorization or Cookie: everything after the name, to
//!    the end of the line (a passphrase may be several words), or to the closing quote.
//! 4. Any other named secret (`upload_token`, `api_key`, `secret`, `private_key`, `seed`,
//!    `credential`...): its value, to the next space or separator.
//! 5. Recovery-phrase words: eight or more words of the BIP39 list in a row, numbered or not. The
//!    app never logs the phrase; this is the guard behind that. (The send itself is also held to
//!    the person's OWN phrase, four words in order: send_log.rs, `guard_stops`.)
//! 6. The person's folder name in a path (`C:\Users\<name>`, `/home/<name>`, `/Users/<name>`).
//! 7. Network card addresses (MAC), then IP addresses, version 4 and 6, each down to a placeholder.
//!    The loopback addresses (127.x.x.x, ::1) stay: they are every device's own and name nobody.
//! 8. Any run of 13 or more hexadecimal characters (a public key, a hash, a seed): its first 12
//!    characters stay, the most of a public key this copy ever shows. A plain number under 20
//!    digits (a time in milliseconds, a size) is not a key.
//! 9. Random-looking text of 20 characters or more (base64, base58, a UUID): its first 6 characters
//!    stay.
//!
//! The patterns are compiled once (`LazyLock`): they are constants of the program, not data that
//! can go stale, so the no-caches rule's reuse switch has nothing to turn off here.

use regex::{Captures, Regex};
use std::sync::LazyLock;

const HIDDEN: &str = "(hidden)";
const IP: &str = "(ip address)";
const DEVICE: &str = "(device address)";
const WORDS: &str = "(recovery words hidden)";
const YOU: &str = "(you)";

/// How many characters of a key stay: "the first 12 hex characters of a public key at most".
pub(crate) const KEY_PREFIX: usize = 12;
/// How many list words in a row count as a recovery phrase's. The list is 2,048 everyday words and
/// a log is written in them ("call: voice audio output device open error" is seven in a row), so
/// five would hide the very lines a helper reads; the shortest phrase is twelve.
const PHRASE_WORDS: usize = 8;

/// The whole log, scrubbed line by line. Lines end in `\n` in the copy whatever they ended in.
pub(crate) fn scrub(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        out.push_str(&scrub_line(line));
        out.push('\n');
    }
    out
}

/// One line, every rule applied in the module's order.
pub(crate) fn scrub_line(line: &str) -> String {
    let s = BEARER.replace_all(line,|c: &Captures| format!("{} {HIDDEN}", &c[1])).into_owned();
    let s = to_end_of_line(&s);
    let s = named_values(&s);
    let s = phrase_words(&s);
    let home = |c: &Captures| format!("{}{YOU}{}", &c[1], c.get(2).map_or("", |m| m.as_str()));
    let s = WIN_HOME.replace_all(&s, home).into_owned();
    let s = UNIX_HOME.replace_all(&s, home).into_owned();
    let s = MAC.replace_all(&s, DEVICE).into_owned();
    let s = replace_where(&s, &IPV4, is_ipv4, |_| IP.to_string());
    let s = replace_where(&s, &IPV6, is_ipv6, |_| IP.to_string());
    let s = replace_where(&s, &HEX, |_, m| !is_plain_number(m), |m| format!("{}{HIDDEN}", humanity_core::text::prefix(m, KEY_PREFIX)));
    replace_where(&s, &RANDOM, |_, m| looks_random(m), |m| format!("{}{HIDDEN}", humanity_core::text::prefix(m, 6)))
}

static BEARER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(bearer)\s+[A-Za-z0-9._~+/=\-]+").unwrap());

/// A name made of parts joined by `_` or `-`, one of which is `words` (so `vault_passphrase` and
/// `pin` match and `mapping` does not), then `=` or `:` (a JSON name's closing quote allowed).
fn named(words: &str, value: &str) -> Regex {
    Regex::new(&format!(r#"(?i)\b((?:[a-z0-9]+[_\-])*(?:{words})(?:[_\-][a-z0-9]+)*"?\s*[=:]\s*){value}"#)).unwrap()
}

static TO_END: LazyLock<Regex> =
    LazyLock::new(|| named(r"passphrase|password|passwd|pwd|pin|mnemonic|phrase|authorization|cookie", r"(.+)$"));

/// Rule 3: everything after the name goes, to the end of the line; a quoted value only to its
/// closing quote, and the rest of the line is looked at again.
fn to_end_of_line(s: &str) -> String {
    let Some(c) = TO_END.captures(s) else { return s.to_string() };
    let (whole, name, value) = (c.get(0).unwrap(), &c[1], &c[2]);
    let before = &s[..whole.start()];
    if value.starts_with(HIDDEN) {
        return format!("{before}{name}{HIDDEN}{}", to_end_of_line(&value[HIDDEN.len()..]));
    }
    let quote = value.chars().next().filter(|q| matches!(q, '"' | '\''));
    match quote.and_then(|q| value[1..].find(q)) {
        Some(end) => format!("{before}{name}{HIDDEN}{}", to_end_of_line(&value[end + 2..])),
        None => format!("{before}{name}{HIDDEN}"),
    }
}

static NAMED: LazyLock<Regex> = LazyLock::new(|| {
    named(
        r"token|ticket|secret|apikey|privkey|seed|credential|credentials|(?:api|private|secret|aes|enc|encryption|file|session|shared)[_\-]?key",
        r#"("[^"]*"|'[^']*'|[^\s,;&)\]}>#]+)"#,
    )
});

/// Rule 4: a named secret's value goes, to the next space or separator.
fn named_values(s: &str) -> String {
    NAMED
        .replace_all(s, |c: &Captures| if c[2].starts_with("(hidden") { c[0].to_string() } else { format!("{}{HIDDEN}", &c[1]) })
        .into_owned()
}

static TOKEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\S+").unwrap());

/// Rule 5: a run of `PHRASE_WORDS` or more BIP39 words becomes one placeholder. A number between
/// two words ("1. zoo 2. zone", as a backup screen shows a phrase) does not end a run.
fn phrase_words(s: &str) -> String {
    let list = bip39::Language::English;
    let mut out = String::with_capacity(s.len());
    let mut kept = 0; // how far `s` has been copied to `out`
    let mut run: Option<(usize, usize, usize)> = None; // first word's start, last word's end, words
    let close = |run: &mut Option<(usize, usize, usize)>, out: &mut String, kept: &mut usize| {
        if let Some((start, end, n)) = run.take() {
            if n >= PHRASE_WORDS {
                out.push_str(&s[*kept..start]);
                out.push_str(WORDS);
                *kept = end;
            }
        }
    };
    for m in TOKEN.find_iter(s) {
        let core = m.as_str().trim_matches(|c: char| !c.is_alphanumeric());
        if core.is_empty() || core.chars().all(|c| c.is_ascii_digit()) {
            continue; // punctuation or a number: neither a word nor the end of a run
        }
        if list.find_word(&core.to_lowercase()).is_some() {
            let at = m.start() + m.as_str().find(core).unwrap_or(0);
            run = Some(match run {
                Some((start, _, n)) => (start, at + core.len(), n + 1),
                None => (at, at + core.len(), 1),
            });
        } else {
            close(&mut run, &mut out, &mut kept);
        }
    }
    close(&mut run, &mut out, &mut kept);
    out.push_str(&s[kept..]);
    out
}

// The folder's name runs to the next separator, spaces and all ("Ana Maria"); with no separator
// after it, to the next space.
static WIN_HOME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\b([a-z]:[\\/]+(?:Users|Documents and Settings)[\\/]+)(?:[^\\/"'<>|:*?]+([\\/])|[^\\/\s"'<>|:*?]+)"#).unwrap()
});
static UNIX_HOME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(/home/|/Users/)(?:[^/"']+(/)|[^/\s"']+)"#).unwrap());
static MAC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b[0-9a-f]{2}(?:[:\-][0-9a-f]{2}){5}\b").unwrap());
static IPV4: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").unwrap());
static IPV6: LazyLock<Regex> = LazyLock::new(|| {
    let groups = r"[0-9a-f]{1,4}(?::[0-9a-f]{1,4})*";
    Regex::new(&format!(r"(?i)(?:[0-9a-f]{{1,4}}:){{7}}[0-9a-f]{{1,4}}|(?:{groups})?::(?:{groups})?(?:%[0-9a-z]+)?")).unwrap()
});
static RANDOM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z0-9+/_\-]{20,}={0,2}").unwrap());
static HEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9A-Fa-f]{13,}").unwrap());

/// Replace each match of `re` that `is` says is the real thing (it sees the whole line and the
/// match's place in it, to look at what stands on either side) with `with(match)`.
fn replace_where(s: &str, re: &Regex, is: impl Fn((&str, &str), &str) -> bool, with: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(s.len());
    let mut kept = 0;
    for m in re.find_iter(s) {
        if is((&s[..m.start()], &s[m.end()..]), m.as_str()) {
            out.push_str(&s[kept..m.start()]);
            out.push_str(&with(m.as_str()));
            kept = m.end();
        }
    }
    out.push_str(&s[kept..]);
    out
}

/// Four numbers of 0 to 255 that are not part of a longer dotted number (a five-part version), and
/// not this device's own loopback address.
fn is_ipv4((before, after): (&str, &str), m: &str) -> bool {
    let longer = before.ends_with('.') || (after.starts_with('.') && after[1..].starts_with(|c: char| c.is_ascii_digit()));
    !longer && m.split('.').all(|p| p.parse::<u16>().is_ok_and(|n| n <= 255)) && !m.starts_with("127.")
}

/// An IPv6 address standing on its own: not a piece of a Rust path (`std::io`) or of a longer
/// run of letters, holding a digit (`dead::beef` as a module path has none), and not `::1`.
fn is_ipv6((before, after): (&str, &str), m: &str) -> bool {
    let glued = |c: char| c.is_alphanumeric() || matches!(c, ':' | '_');
    !before.ends_with(glued) && !after.starts_with(glued) && m.contains(|c: char| c.is_ascii_digit()) && m != "::1"
}

/// Whether `m` reads as random characters rather than words: it holds a digit and a letter, and
/// its letters and digits change kind (capital, small, digit) between neighbours at least three
/// times in ten. Words and paths change kind rarely ("furniture/Chair01": 3 times in 16); base64
/// changes six times in ten. A name written in one case with underscores
/// (`DXGI_FORMAT_R8G8B8A8_UNORM`, a graphics format a helper needs) is a name: base64 of this
/// length in a single case does not happen.
fn looks_random(m: &str) -> bool {
    let one_case = !m.contains(|c: char| c.is_ascii_lowercase()) || !m.contains(|c: char| c.is_ascii_uppercase());
    if m.contains('_') && one_case {
        return false;
    }
    let kinds: Vec<u8> = m
        .chars()
        .filter_map(|c| match c {
            'A'..='Z' => Some(0),
            'a'..='z' => Some(1),
            '0'..='9' => Some(2),
            _ => None,
        })
        .collect();
    if kinds.len() < 2 || !kinds.contains(&2) || !kinds.iter().any(|k| *k != 2) {
        return false;
    }
    let changes = kinds.windows(2).filter(|w| w[0] != w[1]).count();
    changes * 10 >= (kinds.len() - 1) * 3
}

/// A number, not a key: digits only, and shorter than any key (a time in nanoseconds is 19).
fn is_plain_number(m: &str) -> bool {
    m.len() < 20 && m.chars().all(|c| c.is_ascii_digit())
}
