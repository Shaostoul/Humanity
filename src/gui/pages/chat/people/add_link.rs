//! MY CODE'S LINK (2026-11-30; docs/design/chat-layout.md, "Finding and adding people"): the link
//! a person's QR code holds, which lets someone add them, and what the app does with one.
//!
//! ```text
//! https://<the server>/add#<code>
//! ```
//!
//! - `<the server>`: the server the person is on (the village's own): the website's page there
//!   shows who this is (web/pages/add.html, for a phone without this app, whose camera app opens
//!   the link in its browser), and this app opens the person's card on that server.
//! - `<code>`: the person's did:hum identifier without its `did:hum:` prefix, base58 of the first
//!   16 bytes of BLAKE3 of their Dilithium3 public key (crates/humanity-protocol/src/did.rs), about
//!   22 characters. The whole key (3,904 hex characters) does not fit in a QR code a cheap phone's
//!   camera reads; the server resolves the code to the key (`GET /api/v2/did/did:hum:<code>`,
//!   which answers for every member, src/relay/storage/dids.rs).
//! - After `#`, which a browser never sends to a server, so no server log records who is added.
//!
//! THE LINK GRANTS NOTHING. Whoever opens it can only send a contact request (engine/reach.rs, the
//! request that carries only their name), which the person accepts or ignores; it shows their name
//! and public key, which the server already shows its members, and never their messages. So there
//! is no "make a new link": the code is the key's own, and a new one would need a code held by the
//! server for each person (a table this project keeps off its servers). Who may ask is the
//! person's "Who can reach me" (Settings > Safety), and Block.
//!
//! OPENING ONE ([`open_code`]): the person is looked for among the people this app already knows
//! (the server's members, friends, conversations) by their key's code, else asked of the server on
//! a worker thread ([`poll`] each frame picks the answer up); found, their card opens, where Add
//! sends the request only when tapped. The app's link router (chatreach's) calls [`open_code`]
//! for an `https://<server>/add#<code>` it opens on that server.
//!
//! The website's twin is web/shared/add-link.js; both are held to scripts/tests/fixtures/
//! add-link-v1.json.

use std::sync::{Arc, Mutex};

use humanity_core::i18n::{t, tf};

use crate::gui::{GuiState, ToastKind};

/// The website page's path.
pub(crate) const PATH: &str = "/add";
/// A code names 16 bytes (the DID's fingerprint).
const CODE_BYTES: usize = humanity_protocol::did::FINGERPRINT_LEN;
/// Where a lookup's answer waits, in egui's memory.
const LOOKUP_ID: &str = "chat_add_link_lookup";
/// The person whose card was opened by a code, in egui's memory (the card says so).
pub(crate) const FROM_CODE_ID: &str = "chat_add_link_from_code";

/// What an add link names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AddLink {
    /// The scheme and host (and a port that is not the scheme's own), lower case.
    pub origin: String,
    pub code: String,
}

/// Whether `code` is a well-formed code: base58 naming exactly 16 bytes.
pub(crate) fn is_code(code: &str) -> bool {
    (16..=30).contains(&code.len()) && bs58::decode(code).into_vec().is_ok_and(|b| b.len() == CODE_BYTES)
}

/// The code of the public key `key_hex` (hex of the Dilithium3 key), or None for no key.
pub(crate) fn code_of_key(key_hex: &str) -> Option<String> {
    let h = key_hex.trim();
    if h.len() < 32 || h.len() % 2 != 0 {
        return None;
    }
    let bytes = hex::decode(h).ok()?;
    let did = humanity_protocol::did::did_for_pubkey(&bytes);
    did.strip_prefix(humanity_protocol::did::DID_HUM_PREFIX).map(str::to_string)
}

/// The did:hum identifier a code stands for.
pub(crate) fn did_of(code: &str) -> String {
    format!("{}{code}", humanity_protocol::did::DID_HUM_PREFIX)
}

/// The link for the key `key_hex` on the server at `origin` ("https://united-humanity.us").
pub(crate) fn link(origin: &str, key_hex: &str) -> Option<String> {
    Some(format!("{}{PATH}#{}", origin.trim_end_matches('/'), code_of_key(key_hex)?))
}

/// What `url` names: an add link (`/add`, `/add/` or `/add.html`, http or https, a code after the
/// `#`), or None for any other address.
pub(crate) fn parse(url: &str) -> Option<AddLink> {
    let u = url::Url::parse(url.trim()).ok()?;
    if u.scheme() != "https" && u.scheme() != "http" {
        return None;
    }
    let path = u.path().trim_end_matches('/');
    if path != PATH && path != format!("{PATH}.html") {
        return None;
    }
    let code = u.fragment().unwrap_or("");
    is_code(code).then(|| AddLink { origin: u.origin().ascii_serialization(), code: code.to_string() })
}

/// The code a page's hash names (`#<code>`, or the website chat's `#add=<code>`), if any.
pub(crate) fn code_of_hash(hash: &str) -> Option<String> {
    let h = hash.strip_prefix('#').unwrap_or(hash);
    let h = h.strip_prefix("add=").unwrap_or(h);
    is_code(h).then(|| h.to_string())
}

/// My own link on the server this app is on, and whether that server can be reached from another
/// network (a code for a server on this computer or a home network opens only there).
pub(crate) fn mine(state: &GuiState) -> Option<(String, bool)> {
    let origin = super::super::channel_link::server_origin(&state.servers.server_url)?;
    let public = url::Url::parse(&origin).ok().and_then(|u| u.host_str().map(super::super::channel_link::is_public_host)).unwrap_or(false);
    Some((link(&origin, &state.profile.profile_public_key)?, public))
}

/// Someone this app already knows whose key's code is `code`: their key and the name it knows.
pub(crate) fn known(state: &GuiState, code: &str) -> Option<(String, String)> {
    let is = |key: &str| code_of_key(key).as_deref() == Some(code);
    if let Some(u) = state.chat.chat_users.iter().find(|u| is(&u.public_key)) {
        return Some((u.public_key.clone(), u.name.clone()));
    }
    if let Some(f) = state.chat.chat_friends.iter().find(|f| is(&f.public_key)) {
        return Some((f.public_key.clone(), f.name.clone()));
    }
    if let Some(d) = state.chat.chat_dms.iter().find(|d| is(&d.user_key)) {
        return Some((d.user_key.clone(), d.user_name.clone()));
    }
    None
}

/// A lookup on its way: the code asked about, and where the worker leaves its answer (the key and
/// the name the server holds, or why not).
#[derive(Clone)]
struct Lookup {
    code: String,
    answer: Arc<Mutex<Option<Result<(String, String), String>>>>,
}

/// Open the card of the person whose code is `code`, on the server this app is on: at once when
/// the app knows them, else once the server has said who it is ([`poll`]). Nothing is sent to the
/// person: their card's Add sends the request, and only when tapped. My own code opens My code.
pub(crate) fn open_code(ctx: &egui::Context, state: &mut GuiState, code: &str) {
    let now = ctx.input(|i| i.time);
    if !is_code(code) {
        state.toast(t("chat.add_link.bad_code"), ToastKind::Error, now);
        return;
    }
    if code_of_key(&state.profile.profile_public_key).as_deref() == Some(code) {
        super::my_code::open(ctx);
        return;
    }
    if let Some((key, name)) = known(state, code) {
        open_card(ctx, state, &key, &name);
        return;
    }
    let base = state.servers.server_url.trim_end_matches('/').to_string();
    if base.is_empty() {
        state.toast(t("chat.add_link.no_server"), ToastKind::Error, now);
        return;
    }
    let lookup = Lookup { code: code.to_string(), answer: Arc::new(Mutex::new(None)) };
    let answer = lookup.answer.clone();
    let did = did_of(code);
    std::thread::spawn(move || {
        let got = resolve(&base, &did);
        if let Ok(mut slot) = answer.lock() {
            *slot = Some(got);
        }
    });
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(LOOKUP_ID), lookup));
    state.toast(t("chat.add_link.looking"), ToastKind::Info, now);
}

/// Ask the server at `base` whose `did` this is: its key (`/api/v2/did/<did>`), then the name it
/// holds for that key (`/api/members/<key>`; a member with no name shows the key's start).
fn resolve(base: &str, did: &str) -> Result<(String, String), String> {
    let agent = crate::net::http::agent_within(std::time::Duration::from_secs(15));
    let body = match agent.get(&format!("{base}/api/v2/did/{did}")).call() {
        Ok(r) => r.into_body().read_to_string().map_err(|_| t("chat.add_link.failed").to_string())?,
        Err(ureq::Error::StatusCode(404)) => return Err(t("chat.add_link.not_here").to_string()),
        Err(_) => return Err(t("chat.add_link.failed").to_string()),
    };
    let v: serde_json::Value = serde_json::from_str(&body).map_err(|_| t("chat.add_link.failed").to_string())?;
    let key = key_of_resolution(&v).ok_or_else(|| t("chat.add_link.failed").to_string())?;
    let name = agent
        .get(&format!("{base}/api/members/{key}"))
        .call()
        .ok()
        .and_then(|r| r.into_body().read_to_string().ok())
        .and_then(|b| serde_json::from_str::<serde_json::Value>(&b).ok())
        .and_then(|m| m["name"].as_str().map(str::to_string))
        .unwrap_or_default();
    Ok((key, name))
}

/// The key (lowercase hex) a did:hum resolution answer names (`current_pubkey_b64`,
/// src/relay/api_v2_did.rs), if it names one.
pub(crate) fn key_of_resolution(answer: &serde_json::Value) -> Option<String> {
    use base64::Engine as _;
    let b64 = answer["current_pubkey_b64"].as_str()?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64).ok()?;
    (!bytes.is_empty()).then(|| hex::encode(bytes))
}

/// Each frame (the Chat page): a lookup's answer, once it has come, opens the card or says why not.
pub(crate) fn poll(ctx: &egui::Context, state: &mut GuiState) {
    let id = egui::Id::unique(LOOKUP_ID);
    let Some(lookup) = ctx.data(|d| d.get_temp::<Lookup>(id)) else { return };
    let got = lookup.answer.lock().ok().and_then(|mut slot| slot.take());
    let Some(got) = got else {
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
        return;
    };
    ctx.data_mut(|d| d.remove::<Lookup>(id));
    let now = ctx.input(|i| i.time);
    match got {
        // The key the server gave is held to the code before anything is shown: a server cannot
        // answer for a code with someone else's key.
        Ok((key, name)) if code_of_key(&key).as_deref() == Some(lookup.code.as_str()) => open_card(ctx, state, &key, &name),
        Ok(_) => state.toast(t("chat.add_link.failed"), ToastKind::Error, now),
        Err(why) => state.toast(tf("chat.add_link.not_opened", &[("why", &why)]), ToastKind::Error, now),
    }
}

/// Open `key`'s card, marked as opened from their code.
fn open_card(ctx: &egui::Context, state: &mut GuiState, key: &str, name: &str) {
    super::super::modals::open_profile(state, key, name);
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(FROM_CODE_ID), key.to_string()));
}

/// Whether `key`'s card, open now, was opened from their code.
pub(crate) fn card_from_code(ctx: &egui::Context, key: &str) -> bool {
    ctx.data(|d| d.get_temp::<String>(egui::Id::unique(FROM_CODE_ID))).is_some_and(|k| k == key)
}

#[cfg(test)]
#[path = "add_link_tests.rs"]
mod add_link_tests;
