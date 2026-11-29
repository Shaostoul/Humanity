//! A person's links to their accounts on other sites, and their "I'm live" (2026-11-29,
//! docs/design/stream-live-status.md, BUG-436).
//!
//! THE SHAPE. A profile carries two link sets, each the JSON text of one object of this shape:
//!
//! ```json
//! {"links":[{"url":"https://twitch.tv/ann","stream":true},{"url":"https://example.org"}],"live":1764400000000}
//! ```
//!
//! - `links`: the person's accounts elsewhere, in their order, each an `https://` address. Any site
//!   at all (CLAUDE.md, infinite-of-x): the apps recognise the sites in data/social/sites.json by
//!   the address's host and show that site's name and icon; any other address shows as a plain
//!   link. `"stream": true` marks a link as a channel the person streams on.
//! - `live`: when the person said "I'm live" (Unix milliseconds), left out while they are not. Only
//!   in a set that holds a stream link, so a "streaming live now" badge always has somewhere to go.
//!   Shown for [`LIVE_SHOWN_FOR_MS`] from then, so a forgotten switch fades by itself.
//!
//! WHO SEES WHICH. The profile's `socials` is the PUBLIC set: everyone on the server sees it, and it
//! is in the signed copy other servers keep (profile_copy.rs). `socials_for_friends` is the set the
//! person keeps for friends: the server shows it only to someone holding their friendship pass, and
//! it never leaves the server (it is in no copy). Each link's own Friends only box decides which set
//! it is saved in; a new link starts as friends only (safe by default, 2026-10-09).
//!
//! The same rules in three places: here (the relay and the desktop app), and the website's twin,
//! web/shared/profile-links.js. scripts/tests/fixtures/profile-links-v1.json holds both to the same
//! answers (`the_shared_fixture_holds` below, scripts/tests/profile-links-web.test.js).

use std::collections::HashSet;

use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::profile_copy::LINKS_MAX_BYTES;

/// The longest link, in bytes.
pub const LINK_MAX_BYTES: usize = 256;
/// The most links one set may hold (the byte limit usually comes first).
pub const LINKS_MAX_COUNT: usize = 50;
/// How long a "streaming live now" badge shows after the person said "I'm live": 12 hours, longer
/// than nearly every stream, so a person who forgets to turn it off is not shown live for days.
pub const LIVE_SHOWN_FOR_MS: u64 = 12 * 60 * 60 * 1000;
/// How far ahead of a clock an "I'm live" time may be (clocks drift): an hour. A server refuses a
/// save whose live time is further ahead of its own clock (`live_ahead`), and no app shows one that
/// is further ahead of its own, so nobody can be shown live for more than about 13 hours (a day
/// until the critic's review of 2026-11-29: a raw client could show LIVE for 36 hours).
pub const LIVE_MAX_AHEAD_MS: u64 = 60 * 60 * 1000;
/// The largest "I'm live" time a set may hold: 2^53 - 1, the largest whole number the website reads
/// exactly, so both apps agree on every value they keep.
pub const LIVE_MAX: u64 = 9_007_199_254_740_991;

/// One link: an `https://` address, and whether the person streams there.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub url: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub stream: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// One link set (`socials` or `socials_for_friends`). Field order is the order of the JSON text
/// both apps write (`to_text`), so two apps writing the same set write the same bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkSet {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<u64>,
}

impl LinkSet {
    /// Whether any link in the set is marked as a stream.
    pub fn has_stream(&self) -> bool {
        self.links.iter().any(|l| l.stream)
    }

    /// The set as the JSON text both apps send: `{}` when empty.
    pub fn to_text(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// Whether the set holds this address.
    fn holds(&self, url: &str) -> bool {
        self.links.iter().any(|l| l.url == url)
    }
}

/// A link set read from its stored text. Text that is not a set (empty, not JSON, the shape before
/// 2026-11-29) reads as an empty set: nothing is shown rather than something guessed.
pub fn parse(text: &str) -> LinkSet {
    if refusal(text).is_some() {
        return LinkSet::default();
    }
    serde_json::from_str(text).unwrap_or_default()
}

/// Why one address cannot be a link, as one of the codes [`refusal`] gives, or None. Checked on
/// the address as written: the apps trim it, and the add box turns other letters into their plain
/// form ([`make_link`]), before they put it in a set.
/// - `link_too_long`: over [`LINK_MAX_BYTES`];
/// - `link_spaces`: a space, a line break or another control character, or a character that would
///   break out of an HTML attribute (angle brackets, quote marks, a backquote, a backslash):
///   never part of an address copied from a browser;
/// - `link_not_ascii`: any character outside plain ASCII (the critic's review of 2026-11-29: a
///   right-to-left mark or a zero-width space showed one address as another, and a Cyrillic "а"
///   made "аpple.com" look like apple.com). A host in another script is kept in its plain form,
///   `xn--...`, so it never looks like another one;
/// - `link_not_https`: not `https://` and a host, or a name or password before the host
///   (`https://google.com@evil.example` goes to evil.example).
pub fn url_refusal(url: &str) -> Option<&'static str> {
    if url.len() > LINK_MAX_BYTES {
        return Some("link_too_long");
    }
    if url.chars().any(|c| c.is_ascii_whitespace() || c.is_ascii_control() || matches!(c, '<' | '>' | '"' | '\'' | '`' | '\\')) {
        return Some("link_spaces");
    }
    if !url.is_ascii() {
        return Some("link_not_ascii");
    }
    let host = url.strip_prefix("https://").unwrap_or("");
    let authority = host.split(['/', '?', '#']).next().unwrap_or("");
    if host.is_empty() || host.starts_with('/') || authority.contains('@') {
        return Some("link_not_https");
    }
    None
}

/// Walks a JSON text and fails on an object that names one key twice, at any depth. serde_json
/// keeps the LAST value of a repeated key, so without this a set holding an earlier, unchecked
/// value (`{"links":[{"url":"javascript:..."}],"links":[]}`) was kept as written while only the
/// later value was checked (the critic's review of 2026-11-29). The website's twin refuses the same
/// texts (web/shared/profile-links.js `scan`).
struct NoRepeatedKeys;

impl<'de> Deserialize<'de> for NoRepeatedKeys {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(NoRepeatedKeysVisitor)
    }
}

struct NoRepeatedKeysVisitor;

impl<'de> Visitor<'de> for NoRepeatedKeysVisitor {
    type Value = NoRepeatedKeys;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("JSON")
    }
    fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
        Ok(NoRepeatedKeys)
    }
    fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
        Ok(NoRepeatedKeys)
    }
    fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
        Ok(NoRepeatedKeys)
    }
    fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
        Ok(NoRepeatedKeys)
    }
    fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
        Ok(NoRepeatedKeys)
    }
    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(NoRepeatedKeys)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        while seq.next_element::<NoRepeatedKeys>()?.is_some() {}
        Ok(NoRepeatedKeys)
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut seen = HashSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if !seen.insert(key) {
                return Err(de::Error::custom("a key named twice"));
            }
            map.next_value::<NoRepeatedKeys>()?;
        }
        Ok(NoRepeatedKeys)
    }
}

/// Why a server refuses a link set as its stored text, as a code, or None when it keeps it:
/// - `links_not_object`: not a JSON object (empty text too: both apps send `{}` for no links);
/// - `links_too_long`: over [`LINKS_MAX_BYTES`];
/// - `links_shape`: a key other than `links` and `live`, a key named twice anywhere, `links` not a
///   list of objects holding only `url` (text) and `stream` (true or false), or `live` not a whole
///   number from 1 to [`LIVE_MAX`] written as one (`1.0` and `1e3` are not);
/// - `links_too_many`: more than [`LINKS_MAX_COUNT`] links;
/// - a link's address ([`url_refusal`]);
/// - `live_without_stream`: `live` in a set with no stream link.
pub fn refusal(text: &str) -> Option<&'static str> {
    if text.len() > LINKS_MAX_BYTES {
        return Some("links_too_long");
    }
    let Ok(Value::Object(map)) = serde_json::from_str::<Value>(text) else {
        return Some("links_not_object");
    };
    if serde_json::from_str::<NoRepeatedKeys>(text).is_err() || map.keys().any(|k| k != "links" && k != "live") {
        return Some("links_shape");
    }
    let mut has_stream = false;
    if let Some(links) = map.get("links") {
        let Some(list) = links.as_array() else {
            return Some("links_shape");
        };
        if list.len() > LINKS_MAX_COUNT {
            return Some("links_too_many");
        }
        for link in list {
            let Some(obj) = link.as_object() else {
                return Some("links_shape");
            };
            if obj.keys().any(|k| k != "url" && k != "stream") {
                return Some("links_shape");
            }
            let Some(url) = obj.get("url").and_then(Value::as_str) else {
                return Some("links_shape");
            };
            match obj.get("stream") {
                None => {}
                Some(Value::Bool(b)) => has_stream |= *b,
                Some(_) => return Some("links_shape"),
            }
            if let Some(why) = url_refusal(url) {
                return Some(why);
            }
        }
    }
    if let Some(live) = map.get("live") {
        // A whole number written as one: serde_json reads `1.0`, `1e3` and anything past u64 as a
        // float, which `as_u64` never gives.
        if !live.as_u64().is_some_and(|t| (1..=LIVE_MAX).contains(&t)) {
            return Some("links_shape");
        }
        if !has_stream {
            return Some("live_without_stream");
        }
    }
    None
}

/// Why a server refuses the two sets together, or None: `link_in_both` when one address is in the
/// public set and the friends' set at once. Neither app writes that, but a merge of two devices'
/// edits once could (the critic's review of 2026-11-29: the website's merge made a link public again
/// after the desktop moved it to friends only), and a link in both is public.
pub fn both_refusal(public: &str, friends: &str) -> Option<&'static str> {
    let (public, friends) = (parse(public), parse(friends));
    public.links.iter().any(|l| friends.holds(&l.url)).then_some("link_in_both")
}

/// Whether an "I'm live" time is further ahead of `now_ms` than [`LIVE_MAX_AHEAD_MS`]: a server
/// refuses to save it.
pub fn live_ahead(live: u64, now_ms: u64) -> bool {
    live > now_ms.saturating_add(LIVE_MAX_AHEAD_MS)
}

/// Whether a set's "I'm live" shows at `now_ms`: said less than [`LIVE_SHOWN_FOR_MS`] ago, and not
/// more than [`LIVE_MAX_AHEAD_MS`] ahead of this clock.
pub fn live_shown(live: Option<u64>, now_ms: u64) -> bool {
    live.is_some_and(|at| !live_ahead(at, now_ms) && now_ms.saturating_sub(at) < LIVE_SHOWN_FOR_MS)
}

/// The two sets a person's links are saved as, from their links in order, each with its Friends
/// only choice, and their "I'm live" time: `(public, for friends)`. The live time goes in the public
/// set when a public link is a stream, else in the friends set when one of those is, else nowhere
/// (no stream link: nothing to be live on).
pub fn split(links: &[(Link, bool)], live: Option<u64>) -> (LinkSet, LinkSet) {
    let mut public = LinkSet::default();
    let mut friends = LinkSet::default();
    for (link, friends_only) in links {
        if *friends_only { &mut friends } else { &mut public }.links.push(link.clone());
    }
    if public.has_stream() {
        public.live = live;
    } else if friends.has_stream() {
        friends.live = live;
    }
    (public, friends)
}

/// A person's links as the two sets hold them, each with whether it is kept for friends (public
/// first, in each set's order), and their "I'm live" time (the later of the two sets').
pub fn join(public: &LinkSet, friends: &LinkSet) -> (Vec<(Link, bool)>, Option<u64>) {
    let links = public.links.iter().map(|l| (l.clone(), false)).chain(friends.links.iter().map(|l| (l.clone(), true))).collect();
    (links, public.live.max(friends.live))
}

/// Where one address stands in a pair of sets: `(kept for friends, a stream)`, None when absent.
type Place = Option<(bool, bool)>;

fn place_in(pairs: &[(Link, bool)], url: &str) -> Place {
    pairs.iter().find(|(l, _)| l.url == url).map(|(l, friends_only)| (*friends_only, l.stream))
}

/// Two devices' edits of the links, put together link by link, the way each privacy word is
/// (2026-11-29, the critic's review: the website took its whole list over the server's, so a link
/// the desktop had moved to friends only went public again). `base` is the pair of sets an edit
/// started from, `local` the edit, `other` what arrived meanwhile (each `(public, friends)` as text).
/// For each address: added or removed by the edit, as the edit has it. Kept by both, each setting on
/// its own (friends only, a stream) from whichever side changed it, the edit first (the second
/// critic's review of 2026-11-29: a link was one setting, so marking it a stream on one device put it
/// back in public over another device's move to friends only). Changed by the edit and removed by
/// `other`, the edit keeps it. Otherwise as `other` has it. The live time the same way. The order is
/// `other`'s, then the edit's new links.
pub fn merge_three(base: (&str, &str), local: (&str, &str), other: (&str, &str)) -> (String, String) {
    let both = |(p, f): (&str, &str)| join(&parse(p), &parse(f));
    let ((b, b_live), (l, l_live), (o, o_live)) = (both(base), both(local), both(other));
    let mut urls: Vec<&str> = o.iter().map(|(link, _)| link.url.as_str()).collect();
    for (link, _) in &l {
        if !urls.contains(&link.url.as_str()) {
            urls.push(&link.url);
        }
    }
    // One setting: the edit's when it changed it, else `other`'s.
    let pick = |b: bool, l: bool, o: bool| if l != b { l } else { o };
    let mut pairs = Vec::new();
    for url in urls {
        let chosen = match (place_in(&b, url), place_in(&l, url), place_in(&o, url)) {
            (pb, pl, _) if pb.is_some() != pl.is_some() => pl,
            (Some(pb), Some(pl), Some(po)) => Some((pick(pb.0, pl.0, po.0), pick(pb.1, pl.1, po.1))),
            (Some(pb), Some(pl), None) if pl != pb => Some(pl),
            (_, _, po) => po,
        };
        if let Some((friends_only, stream)) = chosen {
            pairs.push((Link { url: url.to_string(), stream }, friends_only));
        }
    }
    let live = if l_live != b_live { l_live } else { o_live };
    let (public, friends) = split(&pairs, live);
    (public.to_text(), friends.to_text())
}

/// Whether a copy of someone's public links held elsewhere shows more than their public links here
/// say now (`now`): a link no longer public, or an "I'm live" they have since turned off. Then the
/// copy is narrowed when served and not passed on, and their next device is asked to sign it again,
/// as for a field kept for friends (profile_copy.rs `sign_wanted`; the critic's review of
/// 2026-11-29: a held copy kept a link moved to friends only for good when the re-sign failed).
pub fn links_exposed(held: &str, now: &str) -> bool {
    let (held, now) = (parse(held), parse(now));
    held.links.iter().any(|l| !now.holds(&l.url)) || (held.live.is_some() && now.live.is_none())
}

/// A held copy's public links as anyone may see them by the person's public links here now: only
/// the links still public, and the live time only while they are still live here.
pub fn narrowed(held: &str, now: &str) -> String {
    let (held, now) = (parse(held), parse(now));
    let links = held.links.into_iter().filter(|l| now.holds(&l.url)).collect();
    let set = LinkSet { links, live: None };
    let live = held.live.filter(|_| now.live.is_some() && set.has_stream());
    LinkSet { live, ..set }.to_text()
}

// ── The sites the apps recognise (data/social/sites.json) ──

/// One site of data/social/sites.json: its name and icon, the hosts its addresses use, and how to
/// make a link from a name typed on its own (`{handle}` in `link`). Read by the desktop app; the
/// website reads the same file (web/shared/profile-links.js).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Site {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub hosts: Vec<String>,
    #[serde(default)]
    pub link: Option<String>,
    #[serde(default)]
    pub stream: bool,
}

/// data/social/sites.json as written.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SitesFile {
    pub sites: Vec<Site>,
}

/// The sites file read from its text, refused when a site has no id, no name, no icon or no host,
/// two sites share an id, or a `link` has no `{handle}` or does not start `https://`.
pub fn parse_sites(text: &str) -> Result<Vec<Site>, String> {
    let file: SitesFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let mut seen = std::collections::HashSet::new();
    for s in &file.sites {
        if s.id.trim().is_empty() || s.name.trim().is_empty() || s.icon.trim().is_empty() || s.hosts.is_empty() {
            return Err(format!("site {:?}: an id, a name, an icon and at least one host are needed", s.id));
        }
        if !seen.insert(s.id.as_str()) {
            return Err(format!("site {:?} is listed twice", s.id));
        }
        if let Some(link) = &s.link {
            if !link.contains("{handle}") || !link.starts_with("https://") {
                return Err(format!("site {:?}: its link must start https:// and hold {{handle}}", s.id));
            }
        }
    }
    Ok(file.sites)
}

/// The host of an `https://` address, lower case, without a leading `www.`: what a site's `hosts`
/// are matched against. Empty when the address is not `https://`.
pub fn host_of(url: &str) -> String {
    let Some(rest) = url.strip_prefix("https://") else {
        return String::new();
    };
    let end = rest.find(['/', '?', '#', ':']).unwrap_or(rest.len());
    let host = rest[..end].to_ascii_lowercase();
    host.strip_prefix("www.").map(str::to_string).unwrap_or(host)
}

/// The site an address belongs to: the first whose host is the address's host, or a domain the
/// address's host is under (`m.youtube.com` is YouTube's). None: a plain link.
pub fn site_for<'a>(url: &str, sites: &'a [Site]) -> Option<&'a Site> {
    let host = host_of(url);
    if host.is_empty() {
        return None;
    }
    sites.iter().find(|s| s.hosts.iter().any(|h| host == *h || host.ends_with(&format!(".{h}"))))
}

/// The link a person means by what they typed in the add box, with the site chosen beside it (or
/// none for any link), or why it cannot be one (a code [`refusal`] gives, or `link_needs_whole` when
/// the site has no one shape of address and what was typed is not a whole one):
/// - a whole `https://` address is taken as it is;
/// - with a site whose `link` has `{handle}`, a name on its own (an `@` before it is dropped) goes in
///   its place;
/// - otherwise something shaped like an address without its start (`example.org/me`) gets
///   `https://` in front.
pub fn make_link(site: Option<&Site>, typed: &str) -> Result<String, &'static str> {
    let typed = typed.trim();
    let url = if typed.contains("://") {
        typed.to_string()
    } else if let Some(template) = site.and_then(|s| s.link.as_deref()).filter(|_| !typed.contains('/')) {
        let handle = typed.trim_start_matches('@');
        if handle.is_empty() {
            return Err("link_needs_whole");
        }
        template.replace("{handle}", handle)
    } else if typed.split('/').next().is_some_and(|h| h.contains('.') && !h.contains('@') && !h.starts_with('.') && !h.ends_with('.')) {
        format!("https://{typed}")
    } else {
        return Err("link_needs_whole");
    };
    // An address with letters outside ASCII (a host in another script, a word in another language
    // in the path) is put in its plain form by the WHATWG URL parser, the one browsers use and the
    // website's `new URL` follows: the host as `xn--...`, the rest percent-encoded, so what is kept
    // can never look like another address (the critic's review of 2026-11-29). A host the parser
    // refuses (a right-to-left mark in it, say) is refused.
    let url = if url.is_ascii() {
        url
    } else {
        match url::Url::parse(&url) {
            Ok(parsed) => parsed.as_str().to_string(),
            Err(_) => return Err("link_not_ascii"),
        }
    };
    match url_refusal(&url) {
        Some(why) => Err(why),
        None => Ok(url),
    }
}

#[cfg(test)]
#[path = "profile_links_tests.rs"]
mod tests;
