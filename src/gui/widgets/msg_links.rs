//! The links in a chat message's words (2026-12-22, GitHub #94): which part of a message is a web
//! address, and which part is a named link: words in square brackets, then their address in round
//! ones, with or without angle brackets inside them, the way the server's own bot writes a release
//! post. Until then a named link was drawn as typed, and the address in it kept the `>` after it,
//! so it opened a page that is not there.
//!
//! WORDS CAN HIDE AN ADDRESS, which is how a false link fools people. So a named link always shows
//! the site it opens beside its words ("Release notes (github.com)"), and words that are
//! themselves an address of another site ("[mybank.com](https://other.example)") make no named
//! link: the message stays as typed and every address in it shows as itself. Where a poster's
//! links stay plain words (docs/design/chat-access.md section 5) the whole address stands beside
//! the words instead (`plain_words`).
//!
//! The website's twin is web/shared/message-links.js. Both are held to the same answers by
//! scripts/tests/fixtures/message-links-v1.json (the tests below and
//! scripts/tests/message-links-web.test.js). Pure text rules: `msg_format::parse` turns them into
//! spans, and `widgets::row` draws those.

/// A named link found in a message: its words, the address they open, that address's site, and the
/// char index just past it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct NamedLink {
    pub words: String,
    pub url: String,
    pub site: String,
    pub end: usize,
}

/// Whether `chars` holds `word` at `at`.
fn holds(chars: &[char], at: usize, word: &str) -> bool {
    word.chars().enumerate().all(|(k, c)| chars.get(at + k) == Some(&c))
}

/// How many chars the web address starting at `at` is, or 0 when none starts there. It ends at a
/// space, an angle bracket or the `](` in the middle of a named link; the marks at its end that
/// are the sentence's (or the message's bold or strike) are not its own, and a closing bracket
/// there belongs to it only when it was opened inside it.
pub(super) fn address_len(chars: &[char], at: usize) -> usize {
    let Some(scheme) = ["http://", "https://"].into_iter().find(|s| holds(chars, at, s)) else { return 0 };
    let head = at + scheme.len(); // something must follow it
    let mut end = at;
    while end < chars.len() {
        let c = chars[end];
        if c.is_whitespace() || c < ' ' || c == '<' || c == '>' || holds(chars, end, "](") {
            break;
        }
        end += 1;
    }
    let count = |c: char| chars[at..end].iter().filter(|x| **x == c).count();
    let (round, square) = (count('('), count('['));
    let (mut round_closed, mut square_closed) = (count(')'), count(']'));
    while end > head {
        match chars[end - 1] {
            ')' if round < round_closed => round_closed -= 1,
            ']' if square < square_closed => square_closed -= 1,
            '.' | ',' | '!' | '?' | ';' | ':' | '\'' | '"' | '*' | '~' => {}
            _ => break,
        }
        end -= 1;
    }
    if end > head { end - at } else { 0 }
}

/// The site a web address opens: its host, and its port when it is not the usual one
/// ("github.com"); None for anything that is no http or https address. A name written before the
/// host ("https://mybank.com@other.example") is not the site.
pub(crate) fn site_of(url: &str) -> Option<String> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return None;
    }
    host_of(url)
}

fn host_of(url: &str) -> Option<String> {
    let u = url::Url::parse(url).ok()?;
    let host = u.host_str().filter(|h| !h.is_empty())?;
    Some(u.port().map_or(host.to_string(), |p| format!("{host}:{p}")))
}

/// Whether words may stand for a link to `site`: not when they are an address of another site.
fn honest(words: &str, site: &str) -> bool {
    let whole = words.contains("://");
    if !whole && !reads_as_address(words) {
        return true;
    }
    let bare = |host: &str| host.strip_prefix("www.").unwrap_or(host).to_string();
    let address = if whole { words.to_string() } else { format!("https://{words}") };
    host_of(&address).is_some_and(|h| bare(&h) == bare(site))
}

/// Whether words without `://` read as an address: no space up to a dot, then two letters or more,
/// then their end or the start of a path, a question, a part or a port ("mybank.com/in").
fn reads_as_address(words: &str) -> bool {
    let first = words.split(char::is_whitespace).next().unwrap_or("");
    let chars: Vec<char> = first.chars().collect();
    let ends_here = first.len() == words.len();
    (1..chars.len()).filter(|&i| chars[i] == '.').any(|i| {
        let letters = chars[i + 1..].iter().take_while(|c| c.is_ascii_alphabetic()).count();
        letters >= 2 && chars.get(i + 1 + letters).map_or(ends_here, |c| matches!(c, '/' | '?' | '#' | ':'))
    })
}

/// Whether a named link's words end at `c` or may not hold it: a square bracket, a control
/// character (a line break too), or a mark that turns the reading direction round, which could
/// make the site beside the words read backwards.
fn not_in_words(c: char) -> bool {
    matches!(c, '[' | ']' | '\u{0}'..='\u{1f}' | '\u{7f}' | '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// The named link whose `[` is at `at`, or None.
pub(super) fn named_link_at(chars: &[char], at: usize) -> Option<NamedLink> {
    if chars.get(at) != Some(&'[') {
        return None;
    }
    let mut i = at + 1;
    while i < chars.len() && !not_in_words(chars[i]) {
        i += 1;
    }
    let words: String = chars[at + 1..i].iter().collect();
    let words = words.trim();
    if words.is_empty() || !holds(chars, i, "](") {
        return None;
    }
    i += 2;
    let angled = chars.get(i) == Some(&'<');
    if angled {
        i += 1;
    }
    let from = i;
    let mut depth = 0usize; // an address may hold its own (brackets)
    while i < chars.len() {
        let c = chars[i];
        if c == '<' || c == '>' || c < ' ' || c.is_whitespace() {
            break;
        }
        if !angled && c == '(' {
            depth += 1;
        } else if !angled && c == ')' {
            if depth == 0 {
                break;
            }
            depth -= 1;
        }
        i += 1;
    }
    let url: String = chars[from..i].iter().collect();
    if angled {
        if chars.get(i) != Some(&'>') {
            return None;
        }
        i += 1;
    }
    if chars.get(i) != Some(&')') {
        return None;
    }
    let site = site_of(&url)?;
    honest(words, &site).then(|| NamedLink { words: words.to_string(), url, site, end: i + 1 })
}

/// A message with its named links as plain words, each with its whole address beside it: "Release
/// notes (https://github.com/...)". For a poster whose links are not drawn as links. An inline
/// code span stays as typed.
pub(crate) fn plain_words(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let whole = if chars[i] == '`' { code_len(&chars, i) } else { address_len(&chars, i) };
        if whole > 0 {
            out.extend(&chars[i..i + whole]);
            i += whole;
        } else if let Some(link) = named_link_at(&chars, i) {
            out.push_str(&format!("{} ({})", link.words, link.url));
            i = link.end;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// How many chars the inline code span opening at `at` is, its backticks included, or 0.
fn code_len(chars: &[char], at: usize) -> usize {
    let inside = chars[at + 1..].iter().take_while(|c| **c != '`' && **c != '\n').count();
    if inside > 0 && chars.get(at + 1 + inside) == Some(&'`') { inside + 2 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::widgets::msg_format::{parse, SpanKind};

    fn fixture() -> serde_json::Value {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/message-links-v1.json");
        serde_json::from_str(&std::fs::read_to_string(path).expect("the shared fixture")).expect("it is JSON")
    }

    /// THE SHARED FIXTURE: every row of scripts/tests/fixtures/message-links-v1.json, the answers
    /// the website gives (scripts/tests/message-links-web.test.js): the words on screen, each
    /// link's own words and the address a click on them opens, and the words where a poster's links
    /// stay plain.
    #[test]
    fn a_message_shows_the_words_and_links_the_website_shows() {
        let fx = fixture();
        let rows: Vec<_> = ["cases", "code"].iter().flat_map(|k| fx[*k].as_array().expect("rows").clone()).collect();
        assert!(rows.len() > 16, "the fixture is read: {}", rows.len());
        for row in rows {
            let (why, text) = (row["why"].as_str().unwrap(), row["text"].as_str().unwrap());
            let (shown, spans) = parse(text);
            assert_eq!(shown, row["shown"].as_str().unwrap(), "{why}: its words");
            let chars: Vec<char> = shown.chars().collect();
            let links: Vec<(String, String)> = spans
                .iter()
                .filter_map(|sp| match &sp.kind {
                    SpanKind::Link(url) => Some((chars[sp.start..sp.start + sp.len].iter().collect(), url.clone())),
                    _ => None,
                })
                .collect();
            let want: Vec<(String, String)> = row["links"].as_array().unwrap().iter().map(|l| (l[0].as_str().unwrap().into(), l[1].as_str().unwrap().into())).collect();
            assert_eq!(links, want, "{why}: its links");
            assert_eq!(plain_words(text), row["plain"].as_str().unwrap_or(text), "{why}: its plain words");
        }
    }

    /// The bot's release post as it is sent (.github/workflows/build-desktop.yml): its bold, its one
    /// link, and the site beside the link muted, on the words it belongs to.
    #[test]
    fn the_release_post_has_one_link_and_names_its_site() {
        let (shown, spans) = parse("\u{1F680} **v0.1595.0**: Rooms hold their air \u{b7} [Release notes](<https://github.com/Shaostoul/Humanity/releases/tag/v0.1595.0>)");
        assert_eq!(shown, "\u{1F680} v0.1595.0: Rooms hold their air \u{b7} Release notes (github.com)");
        let on = |kind: fn(&SpanKind) -> bool| -> Vec<String> {
            spans.iter().filter(|s| kind(&s.kind)).map(|s| shown.chars().skip(s.start).take(s.len).collect()).collect()
        };
        assert_eq!(on(|k| matches!(k, SpanKind::Link(_))), ["Release notes"]);
        assert_eq!(on(|k| matches!(k, SpanKind::LinkSite)), ["(github.com)"]);
        assert_eq!(on(|k| matches!(k, SpanKind::Bold)), ["v0.1595.0"]);
    }

    /// The site is the host the address opens, whatever is written before it.
    #[test]
    fn the_site_is_the_host() {
        assert_eq!(site_of("https://example.com/pay?x=1").as_deref(), Some("example.com"));
        assert_eq!(site_of("http://a.example#top").as_deref(), Some("a.example"));
        assert_eq!(site_of("https://mybank.example@other.example/login").as_deref(), Some("other.example"));
        assert_eq!(site_of("https://A.Example:443/").as_deref(), Some("a.example"));
        assert_eq!(site_of("ftp://a.example"), None);
    }
}
