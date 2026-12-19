//! What arrives from outside the app: a tap on one of its notices, and a link that opens it
//! (2026-11-30; docs/design/notifications.md section 13, data/links/kinds.json,
//! android/java/.../Arrive.java).
//!
//! WHY. In a village using the phone app for chat (docs/design/mobile-pilot.md, gaps C1 and C10), a
//! tap on "New message from Ana" has to open Ana's conversation, not the app's front page, and a
//! village admin has to be able to share ONE link that brings a neighbour onto the village server
//! without typing its address. Both come into the app the same way on Android: through the small
//! `Arrive` activity, which keeps what came for the app's thread ([`Arrival`]) and brings the app
//! forward. [`pump`] takes them each frame or so and acts:
//!
//! - **A notice's tap** ([`Arrival::Notice`]) opens its conversation the way the bell's list does
//!   (`gui/pages/chat/notices.rs` `open_entry`), and only on a server already saved here: a notice's
//!   place never adds a server or dials one. It waits until the app is ready (first run done, the
//!   identity unlocked), so a tap that started the app opens the conversation once the person has
//!   typed their passphrase.
//! - **A link** ([`Arrival::Link`]) goes through the ROUTER, [`route`]: the link kinds are DATA
//!   (data/links/kinds.json: each kind's path and its parameters, each parameter's shape checked
//!   here before any handler sees it), and [`handle`] maps a kind's id to the code that answers it.
//!   A new kind (chatpeople's "add this person" is next) is a row in the file and an arm in
//!   [`handle`]; the manifest claims the whole `humanityos://` scheme once, so it needs no change.
//!   A LINK ONLY EVER ASKS: the join kind shows "Join <server>?" with the server's address and
//!   what joining shows it (src/links/join.rs), and nothing connects until the person says yes,
//!   because joining hands the server their public key and their name. A link anyone can make,
//!   from any web page, so it is never trusted further than "show the person a question".
//!
//! On a desktop nothing arrives this way yet (no scheme is registered with the operating system);
//! the router, the asks and the opening run there all the same, which is how the tests drive them.

pub mod add;
pub mod join;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::gui::GuiState;
use crate::notifications::clicks::Place;

/// The data file, under the data folder.
pub const REL: &str = "links/kinds.json";
/// A link longer than this is not one of ours (Arrive.java's MAX_LINK says the same).
pub const MAX_LINK: usize = 2048;
/// How long the app waits between asks to Android for something that arrived, when nothing else
/// (the window coming back into focus) asks sooner: a JNI call, so not every frame.
pub const POLL_EVERY: std::time::Duration = std::time::Duration::from_secs(1);
/// At most this many arrivals wait for the app to be ready; the oldest go first.
const HELD: usize = 8;

/// Every kind of link, as the data file has them.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Kinds {
    /// The scheme the manifest claims (`humanityos`).
    pub scheme: String,
    pub kinds: Vec<Kind>,
}

/// One kind of link.
#[derive(Debug, Clone, Deserialize)]
pub struct Kind {
    pub id: String,
    /// What follows `<scheme>://`.
    pub path: String,
    /// Its name in words (an i18n key).
    pub label: String,
    #[serde(default)]
    pub params: Vec<Param>,
    /// The kind's website form, when it has one: an https (or http) link on any server, whose
    /// origin is the `server` parameter and whose fragment is `fragment` (chatpeople's add link,
    /// `https://<server>/add#<code>`). Read the same as the scheme's form, every shape checked.
    #[serde(default)]
    pub web: Option<WebForm>,
}

/// A kind's website form (see [`Kind::web`]).
#[derive(Debug, Clone, Deserialize)]
pub struct WebForm {
    /// The paths it lives at on a server (`/add`, `/add/`, `/add.html`).
    pub paths: Vec<String>,
    /// The parameter its origin fills.
    pub server: String,
    /// The parameter its fragment (after `#`, which no browser sends to a server) fills.
    pub fragment: String,
}

/// One parameter a kind takes.
#[derive(Debug, Clone, Deserialize)]
pub struct Param {
    pub name: String,
    pub shape: Shape,
    #[serde(default)]
    pub required: bool,
    /// The most characters it may have.
    pub max: usize,
}

/// What a parameter must look like (the data file's `_comment` says each in words).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    /// An http or https address: no user name or password, no spaces, no fragment.
    Server,
    /// A short line of words: control characters removed, cut at `max` characters.
    Text,
    /// Hex, as a public key is written.
    Key,
    /// A code in URL-safe letters (`A-Z a-z 0-9 - _ . ~`), as a person's add code is written
    /// (base58).
    Token,
}

impl Kinds {
    pub fn parse(text: &str) -> Result<Kinds, String> {
        serde_json::from_str(text).map_err(|e| format!("{REL}: {e}"))
    }
}

/// The file, read once for the run (the data folder's copy, or the one built into the app).
pub fn kinds() -> &'static Kinds {
    static FILE: OnceLock<Kinds> = OnceLock::new();
    FILE.get_or_init(|| {
        humanity_core::embedded_data::load_text_or_embedded(&humanity_core::storage::data_dir(), REL, Kinds::parse).unwrap_or_else(|e| {
            log::warn!("{e}: no link opens the app this run");
            Kinds::default()
        })
    })
}

/// A link the router read: its kind and its checked parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub kind: String,
    pub params: BTreeMap<String, String>,
}

impl Link {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.params.get(name).map(String::as_str)
    }
}

/// Why the router refused a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// Not a link of our scheme, or too long to be one.
    NotOurs,
    /// Our scheme, a kind this version does not know (a newer app's link).
    Unknown(String),
    /// A parameter the kind needs is missing.
    Missing(String),
    /// A parameter is not the shape its kind says, or comes twice.
    Bad(String),
}

impl Refused {
    /// The words a person sees (data/i18n/en.json).
    pub fn words_key(&self) -> &'static str {
        match self {
            Refused::NotOurs | Refused::Missing(_) | Refused::Bad(_) => "links.refused",
            Refused::Unknown(_) => "links.unknown",
        }
    }
}

/// Read `link` against `kinds`: its kind by path, and each of the kind's parameters checked
/// against its shape. Parameters the kind does not name are ignored (a newer app may add some).
pub fn route(kinds: &Kinds, link: &str) -> Result<Link, Refused> {
    let link = link.trim();
    if link.len() > MAX_LINK || kinds.scheme.is_empty() {
        return Err(Refused::NotOurs);
    }
    let (scheme, rest) = link.split_once("://").ok_or(Refused::NotOurs)?;
    if scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http") {
        return route_web(kinds, scheme, rest);
    }
    if !scheme.eq_ignore_ascii_case(&kinds.scheme) {
        return Err(Refused::NotOurs);
    }
    // A fragment is no part of any kind.
    let rest = rest.split('#').next().unwrap_or("");
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    let path = path.trim_matches('/');
    let kind = kinds.kinds.iter().find(|k| k.path.eq_ignore_ascii_case(path)).ok_or_else(|| Refused::Unknown(path.chars().take(40).collect()))?;
    let mut given: BTreeMap<String, String> = BTreeMap::new();
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let name = percent_decode(name).ok_or_else(|| Refused::Bad(name.to_string()))?;
        let value = percent_decode(value).ok_or_else(|| Refused::Bad(name.clone()))?;
        if given.insert(name.clone(), value).is_some() {
            return Err(Refused::Bad(name));
        }
    }
    checked(kind, &given)
}

/// A kind's website form (`https://<server><path>#<fragment>`): the kind whose `web.paths` has the
/// link's path, its origin as the server parameter and its fragment as the other. Anything else on
/// the web is not ours.
fn route_web(kinds: &Kinds, scheme: &str, rest: &str) -> Result<Link, Refused> {
    let (before, fragment) = rest.split_once('#').unwrap_or((rest, ""));
    let before = before.split('?').next().unwrap_or("");
    let (authority, path) = before.find('/').map(|i| (&before[..i], &before[i..])).unwrap_or((before, "/"));
    let kind = kinds
        .kinds
        .iter()
        .find(|k| k.web.as_ref().is_some_and(|w| w.paths.iter().any(|p| p == path)))
        .ok_or(Refused::NotOurs)?;
    let web = kind.web.as_ref().ok_or(Refused::NotOurs)?;
    let mut given = BTreeMap::new();
    given.insert(web.server.clone(), format!("{}://{}", scheme.to_ascii_lowercase(), authority.to_ascii_lowercase()));
    let fragment = percent_decode(fragment).ok_or_else(|| Refused::Bad(web.fragment.clone()))?;
    given.insert(web.fragment.clone(), fragment);
    checked(kind, &given)
}

/// `kind`'s parameters out of `given`, each checked against its shape.
fn checked(kind: &Kind, given: &BTreeMap<String, String>) -> Result<Link, Refused> {
    let mut params = BTreeMap::new();
    for p in &kind.params {
        let checked = given.get(&p.name).and_then(|v| check(p.shape, v, p.max));
        match (checked, given.get(&p.name).is_some_and(|v| !v.trim().is_empty())) {
            (Some(v), _) => {
                params.insert(p.name.clone(), v);
            }
            (None, true) => return Err(Refused::Bad(p.name.clone())),
            (None, false) if p.required => return Err(Refused::Missing(p.name.clone())),
            (None, false) => {}
        }
    }
    Ok(Link { kind: kind.id.clone(), params })
}

/// `value` in its shape, or `None` when it is not that shape (or empty).
fn check(shape: Shape, value: &str, max: usize) -> Option<String> {
    match shape {
        Shape::Server => {
            let v = value.trim();
            if v.chars().count() > max || v.chars().any(|c| c.is_whitespace() || c.is_control()) || v.contains('#') {
                return None;
            }
            let lower = v.to_ascii_lowercase();
            let rest = lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://"))?;
            let authority = rest.split(['/', '?']).next().unwrap_or("");
            // A user name or password in the address could make "village.example@evil.example"
            // read as the village (the part before @ is a login, the host comes after it).
            if authority.is_empty() || authority.contains('@') || authority.starts_with(':') {
                return None;
            }
            Some(v.trim_end_matches('/').to_string())
        }
        Shape::Text => {
            let cleaned: String = value.chars().filter(|c| !c.is_control()).collect();
            let words = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
            let words: String = words.chars().take(max).collect();
            (!words.is_empty()).then_some(words)
        }
        Shape::Key => {
            let v = value.trim();
            (!v.is_empty() && v.len() <= max && v.chars().all(|c| c.is_ascii_hexdigit())).then(|| v.to_ascii_lowercase())
        }
        Shape::Token => {
            let v = value.trim();
            (!v.is_empty() && v.len() <= max && v.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~'))).then(|| v.to_string())
        }
    }
}

/// `s` with `%XX` decoded and `+` read as a space (how a web page's `encodeURIComponent` and a
/// form write a link); `None` when a `%` is not followed by two hex digits or the bytes are not
/// UTF-8.
fn percent_decode(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                let hex = s.get(i + 1..i + 3)?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

/// Something that arrived from outside the app (on Android, through Arrive.java).
#[derive(Debug, Clone, PartialEq)]
pub enum Arrival {
    /// A tap on one of the app's message notices, with the conversation it opens.
    Notice(Place),
    /// A link (anyone can make one): routed, and only ever asks.
    Link(String),
}

impl Arrival {
    /// What `Arrive.take` hands over: {"notice", server, conversation, room} or {"link", the link}
    /// (android_java.rs's test holds the Java to this order). `None` for anything else.
    pub fn from_java(parts: &[String]) -> Option<Arrival> {
        match parts {
            [kind, server, conversation, room] if kind == "notice" && !server.is_empty() && !conversation.is_empty() => Some(Arrival::Notice(Place {
                server: crate::gui::pages::chat::norm_server_url(server),
                conversation: conversation.clone(),
                room: (!room.is_empty()).then(|| room.clone()),
            })),
            [kind, link] if kind == "link" && !link.is_empty() => Some(Arrival::Link(link.clone())),
            _ => None,
        }
    }
}

/// The links' state for the run. Never saved.
#[derive(Debug, Default)]
pub struct Links {
    /// A join link waiting for the person's answer (src/links/join.rs).
    pub join_ask: Option<join::Ask>,
    /// A person's add link waiting to be opened (src/links/add.rs).
    pub add: Option<add::Pending>,
    /// Words to show once about a link that was refused (an i18n key), taken by [`join::draw`].
    pub refused: Option<&'static str>,
    /// Notices' places waiting until the app is ready ([`ready`]).
    held: Vec<Place>,
    /// When Android was last asked, and whether the window had the focus then.
    last_poll: Option<std::time::Instant>,
    last_focus: bool,
}

/// The app can open a conversation now: the first run done, and the identity unlocked.
pub fn ready(state: &GuiState) -> bool {
    state.shell.onboarding_complete && state.identity.identity_keys.is_some() && !state.identity.passphrase_needed
}

/// Act on what arrived (the module docs).
pub fn arrive(state: &mut GuiState, arrival: Arrival) {
    match arrival {
        Arrival::Notice(place) => {
            if ready(state) {
                open(state, &place);
            } else {
                let held = &mut state.tools.links.held;
                if held.len() >= HELD {
                    held.remove(0);
                }
                held.push(place);
            }
        }
        Arrival::Link(text) => match route(kinds(), &text) {
            Ok(link) => handle(state, &link),
            Err(why) => {
                // The link itself stays out of the log: it may name a person or a server.
                log::info!("links: a link was refused ({})", match why {
                    Refused::NotOurs => "not ours",
                    Refused::Unknown(_) => "an unknown kind",
                    Refused::Missing(_) => "a parameter missing",
                    Refused::Bad(_) => "a parameter of the wrong shape",
                });
                state.tools.links.refused = Some(why.words_key());
            }
        },
    }
}

/// The kinds this version answers, each by its id in the data file ([`handle`]'s arms; a test
/// holds the two together).
pub const HANDLED: &[&str] = &["join", "add"];

/// Answer a routed link by its kind. Every arm only ASKS (the module docs).
fn handle(state: &mut GuiState, link: &Link) {
    match link.kind.as_str() {
        "join" => join::ask(state, link),
        "add" => add::take(state, link),
        _ => state.tools.links.refused = Some(Refused::Unknown(link.kind.clone()).words_key()),
    }
}

/// Open a notice's conversation, on a server already saved here (`open_entry` refuses any other).
fn open(state: &mut GuiState, place: &Place) {
    log::info!("links: a notice's tap opens its conversation");
    crate::gui::pages::chat::notices::open_entry(state, &place.entry());
}

/// Every frame (engine/frame_ui_run.rs): on Android, take what arrived when the window has just
/// come back into focus or a second has passed ([`POLL_EVERY`]); then open the notices' places that
/// waited, and a waiting add link, once the app is ready. `focused`: the window has the focus now.
pub fn pump(ctx: &egui::Context, state: &mut GuiState, focused: bool) {
    let now = std::time::Instant::now();
    let regained = focused && !state.tools.links.last_focus;
    let due = state.tools.links.last_poll.is_none_or(|t| now.duration_since(t) >= POLL_EVERY);
    state.tools.links.last_focus = focused;
    if regained || due {
        state.tools.links.last_poll = Some(now);
        for arrival in take_from_android() {
            arrive(state, arrival);
        }
    }
    if ready(state) && !state.tools.links.held.is_empty() {
        for place in std::mem::take(&mut state.tools.links.held) {
            open(state, &place);
        }
    }
    add::pump(ctx, state);
}

/// Everything Arrive.java keeps, taken. Nothing on a desktop.
fn take_from_android() -> Vec<Arrival> {
    #[cfg(target_os = "android")]
    {
        let mut out = Vec::new();
        // At most a few: Arrive keeps eight.
        for _ in 0..HELD {
            match humanity_core::platform::android_jni::arrive_take() {
                Ok(Some(parts)) => match Arrival::from_java(&parts) {
                    Some(a) => out.push(a),
                    None => log::warn!("links: Android handed over something that is not an arrival"),
                },
                Ok(None) => break,
                Err(e) => {
                    log::warn!("links: could not ask Android what arrived: {e}");
                    break;
                }
            }
        }
        out
    }
    #[cfg(not(target_os = "android"))]
    {
        Vec::new()
    }
}

#[cfg(test)]
mod tests;
