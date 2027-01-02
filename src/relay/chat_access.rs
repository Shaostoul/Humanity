//! Chat access levels on the server (2026-11-02, docs/design/chat-access.md): who a key is here,
//! whether its socket may be sent a channel's lines, the check every channel line meets, and the
//! routes a channel's history, pins and reactions are read through.
//!
//! The levels and the rules themselves are `humanity_protocol::chat_access`, shared with the
//! desktop app. This file is what needs the database.
//!
//! THE ROUTES. A request without a member's signature (`GET /api/messages`, `/api/pins`,
//! `/api/reactions`) is answered for a channel that reads at Anyone only, with only what was posted
//! after the channel opened to Anyone and with no poster's key (the design's section 4.1). Any other
//! channel answers 401 and the level it needs. A member reads with `POST` on the same routes, signed
//! with their Dilithium3 key over [`access::read_purpose`] then the time (fresh for five minutes,
//! used once): the whole history, keys included, when their rank admits the channel's read level
//! (403 when it does not). `GET /api/channels` lists the Anyone channels for the website's read-only
//! view. Every refusal is `{"error": words, "read_level": level}`.
//!
//! PAGES OF HISTORY (BUG-552, 2026-12-18). A read of messages gives the newest page, the posts
//! `after` a row id (a poll), or the newest posts `before` one (scrolling back: the answer's
//! `older` is the `before` of the page before it, 0 at the channel's first post). Both apps
//! read back that way until the start, so a channel's whole history is reachable, inside the same
//! read level and, for a visitor, the same time the channel opened to Anyone.

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;

use humanity_protocol::chat_access::{self as access, PostLevel, PostRefusal, Rank, ReadLevel};

use crate::relay::api::{MessagesResponse, PinEntry, PinsResponse, ReactionEntry, ReactionsResponse};
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::Storage;

/// The rank `key` holds on this server. A bot (`bot_*`) signed in with the server's own bot secret
/// (L-1), so it is the operator's and trusted as before; anyone else needs a chosen name here to be
/// more than a visitor, and a banned key is a visitor whatever its role.
pub fn rank_of(db: &Storage, key: &str) -> Rank {
    if key.is_empty() {
        return Rank::Visitor;
    }
    if key.starts_with("bot_") {
        return Rank::Admin;
    }
    if db.current_name_for_key(key).ok().flatten().is_none() || db.is_banned(key).unwrap_or(false) {
        return Rank::Visitor;
    }
    let role = db.get_role(key).unwrap_or_default();
    // The built-in names decide by themselves; only a role the admins made needs its trust level.
    let trust = match role.as_str() {
        "" | "member" | "unverified" | "muted" | "verified" | "donor" | "mod" | "moderator" | "admin" | "owner" => 0,
        custom => db.role_def(custom).trust_level,
    };
    access::rank_for_member(&role, trust)
}

/// A channel's read and post levels and when it opened to Anyone. A channel this server does not
/// have reads and posts at Members, the safe default.
pub fn levels(db: &Storage, channel: &str) -> (ReadLevel, PostLevel, i64) {
    db.channel_access(channel).unwrap_or((ReadLevel::Members, PostLevel::Members, 0))
}

/// Set a channel's levels from the words an admin's app sent (`channel_update`, the registry's
/// `channels.access`): a level not given, or a word naming none, keeps what the channel has.
/// Returns false when there is no such channel.
pub fn set_levels(db: &Storage, channel: &str, read: Option<&str>, post: Option<&str>) -> bool {
    let Some((now_read, now_post, _)) = db.channel_access(channel) else { return false };
    let read = read.and_then(ReadLevel::parse).unwrap_or(now_read);
    let post = post.and_then(PostLevel::parse).unwrap_or(now_post);
    db.set_channel_access(channel, read, post).unwrap_or(false)
}

/// Whether the socket of `key` may be sent `channel`'s lines. An Anyone channel asks nothing more,
/// so the common case is one read.
pub fn may_see(db: &Storage, key: &str, channel: &str) -> bool {
    let (read, _, _) = levels(db, channel);
    read == ReadLevel::Anyone || read.admits(rank_of(db, key))
}

/// Why `key` may not read `channel`, in the words they are told, with the level it reads at; None when
/// they may. A signed read of its history and a join of its voice room (handlers/voice_access.rs) both
/// ask here, so the two never differ.
pub fn read_refusal(db: &Storage, key: &str, channel: &str) -> Option<(&'static str, ReadLevel)> {
    if may_see(db, key, channel) {
        return None;
    }
    let read = levels(db, channel).0;
    let words = if read == ReadLevel::Verified {
        "This channel is for verified people on this server. An admin of this server verifies people."
    } else {
        "This channel is for people with a name on this server."
    };
    Some((words, read))
}

/// The channel whose words, reactions or pins a message to the sockets carries, if it carries any.
/// The send loop (relay.rs) passes a message on only to sockets that [`may_see`] it.
pub fn line_channel(msg: &RelayMessage) -> Option<&str> {
    match msg {
        // Every room without a time of its own: it names no room, so there is none to be kept from.
        RelayMessage::MessagesExpired { channel, .. } => Some(channel.as_str()).filter(|c| !c.is_empty()),
        RelayMessage::Chat { channel, .. }
        | RelayMessage::FederatedChat { channel, .. }
        | RelayMessage::Edit { channel, .. }
        | RelayMessage::Reaction { channel, .. }
        | RelayMessage::PinsSync { channel, .. }
        | RelayMessage::PinAdded { channel, .. }
        | RelayMessage::PinRemoved { channel, .. }
        | RelayMessage::LinkPreviews { channel, .. }
        | RelayMessage::RoomMore { channel, .. }
        | RelayMessage::MessageDeleted { channel, .. } => Some(channel.as_str()),
        _ => None,
    }
}

/// Whether a channel's new lines may travel to linked servers: only a channel anyone may read (a
/// peer shows what it receives to its own visitors), whatever its Federated tick says.
pub fn travels(db: &Storage, channel: &str) -> bool {
    levels(db, channel).0 == ReadLevel::Anyone
}

/// The words a refused line's sender is told.
fn refusal_words(why: PostRefusal, channel: &str) -> String {
    match why {
        PostRefusal::CannotRead(ReadLevel::Verified) | PostRefusal::PostLevel(PostLevel::Verified) => format!(
            "Not sent: only verified people can post in #{channel}. An admin of this server verifies people."
        ),
        PostRefusal::CannotRead(_) => format!("Not sent: only people with a name on this server can post in #{channel}."),
        PostRefusal::PostLevel(PostLevel::Mods) => format!("Not sent: only moderators and admins can post in #{channel}."),
        PostRefusal::PostLevel(PostLevel::Members) => format!("Not sent: choose a name on this server to post in #{channel}."),
        PostRefusal::MassMention => "Not sent: @everyone and @here are for this server's moderators and admins.".to_string(),
        PostRefusal::TooManyLinks { links } => format!(
            "Not sent: one link a message until an admin of this server verifies you (this one has {links})."
        ),
        PostRefusal::Attachment => {
            "Not sent: pictures and files need a verified account. An admin of this server verifies people.".to_string()
        }
    }
}

/// Whether `key`'s line `content` in `channel` is refused: the channel's levels, then for a member
/// below Verified one link and no attachment. When it is, the sender has been told why, in words
/// and as `chat_refused`, so their own copy is marked "Not sent". Asked after the slash commands
/// (a command is not a post).
pub fn post_refused(state: &Arc<RelayState>, key: &str, channel: &str, content: &str, timestamp: u64) -> bool {
    let (read, post, _) = levels(&state.db, channel);
    let Some(why) = access::post_refusal(read, post, rank_of(&state.db, key), content) else {
        return false;
    };
    let words = refusal_words(why, channel);
    let _ = state.broadcast_tx.send(RelayMessage::Private { to: key.to_string(), message: words });
    let _ = state.broadcast_tx.send(RelayMessage::ChatRefused {
        wait_s: None,
        to: key.to_string(),
        timestamp,
        reason: why.reason().to_string(),
        limit: None,
        channel_limit: false,
    });
    true
}

/// #global's reactions for the socket of `key` at sign-in, or none when it may not read #global.
pub fn main_channel_reactions(db: &Storage, key: &str) -> Result<Vec<crate::relay::storage::ReactionRecord>, rusqlite::Error> {
    if may_see(db, key, humanity_protocol::chat_access::MAIN_CHANNEL) { db.load_channel_reactions(humanity_protocol::chat_access::MAIN_CHANNEL, 500) } else { Ok(Vec::new()) }
}

/// #global's pins for the socket of `key` at sign-in, or none when it may not read #global.
pub fn main_channel_pins(db: &Storage, key: &str) -> Result<Vec<crate::relay::storage::PinnedMessageRecord>, rusqlite::Error> {
    if may_see(db, key, humanity_protocol::chat_access::MAIN_CHANNEL) { db.get_pinned_messages(humanity_protocol::chat_access::MAIN_CHANNEL) } else { Ok(Vec::new()) }
}

// ── The routes ──

/// A refusal: the status, the words, and the level the channel reads at.
fn refuse(status: StatusCode, words: &str, read: ReadLevel) -> Response {
    (status, Json(json!({ "error": words, "read_level": read.as_str() }))).into_response()
}

/// The channel a visitor's word names (2026-11-03, a link to a channel, `/chat#fire-disciples`): its
/// id and levels. The word is the channel's id, else the same id or the channel's shown name
/// written in any case (an admin can rename what a channel shows; the link a person holds may
/// carry either). The common case, an id as the server keeps it, is one primary-key read; only a
/// miss reads the channel list.
fn visitor_channel(db: &Storage, word: &str) -> Option<(String, ReadLevel, i64)> {
    if let Some((read, _, since)) = db.channel_access(word) {
        return Some((word.to_string(), read, since));
    }
    let want = word.trim().to_lowercase();
    let (id, _, _, _) = db
        .list_channels()
        .unwrap_or_default()
        .into_iter()
        .find(|(id, name, _, _)| id.to_lowercase() == want || name.trim().to_lowercase() == want)?;
    db.channel_access(&id).map(|(read, _, since)| (id, read, since))
}

/// For a request without a member's signature: when the channel `word` names reads at Anyone, its
/// id and the time it opened (only posts after it are answered); otherwise the refusal. A channel
/// for members (or for verified people) answers 401 with its level and nothing else of it, not its
/// id, not its words; a word that names no channel here answers 404, so a visitor holding a link to
/// one is told it is not there instead of being told to sign in for something that does not exist.
/// That tells a visitor whether the name in the link they hold is a channel here, and no more:
/// what any key is told anyway, since every signed-in socket is sent the whole channel list.
fn open_to_visitors(db: &Storage, word: &str) -> Result<(String, i64), Response> {
    match visitor_channel(db, word) {
        Some((id, ReadLevel::Anyone, since)) => Ok((id, since)),
        Some((_, read, _)) => Err(refuse(
            StatusCode::UNAUTHORIZED,
            "This channel is for people with a name on this server: sign in to the chat to read it.",
            read,
        )),
        None => Err((StatusCode::NOT_FOUND, Json(json!({ "error": "There is no channel by that name on this server." }))).into_response()),
    }
}

/// A member's signed read of one channel: the routes' POST body.
#[derive(Debug, Deserialize)]
pub struct SignedRead {
    /// The reader's Dilithium3 public key (hex): who they are.
    pub key: String,
    /// When they signed, in milliseconds.
    pub timestamp: u64,
    /// Their Dilithium3 signature (hex) over [`access::read_purpose`] then `\n{timestamp}`.
    pub sig: String,
    /// The channel (default #global).
    #[serde(default)]
    pub channel: Option<String>,
    /// For messages: only those after this row id.
    #[serde(default)]
    pub after: Option<usize>,
    /// For messages: only the newest before this row id (an earlier answer's `older`). Not with
    /// `after`.
    #[serde(default)]
    pub before: Option<usize>,
    /// How many at most.
    #[serde(default)]
    pub limit: Option<usize>,
}

/// Whether a signed read of `what` in `channel` is answered: a signature from `req.key` over the
/// read's purpose, fresh (five minutes, and not from the future), not used before, from a key whose
/// rank admits the channel's read level. The refusal otherwise.
async fn signed_reader(state: &RelayState, req: &SignedRead, what: &str, channel: &str) -> Result<(), Response> {
    use crate::relay::signed_request::SignedRefusal;
    let (read, _, _) = levels(&state.db, channel);
    // Fresh, signed as a request (never a chat line's shape), used once (signed_request.rs).
    let purpose = access::read_purpose(what, channel);
    match crate::relay::signed_request::check(state, &req.key, req.timestamp, &req.sig, &purpose, "chat_read").await {
        Ok(()) => {}
        Err(SignedRefusal::Unsigned) => {
            return Err(refuse(StatusCode::UNAUTHORIZED, "A signed read needs a key and a signature.", read));
        }
        Err(SignedRefusal::Clock) => {
            return Err(refuse(StatusCode::BAD_REQUEST, "The request is too old or from the future: check this computer's clock.", read));
        }
        Err(other) => return Err(refuse(other.status(), &other.words(), read)),
    }
    match read_refusal(&state.db, &req.key, channel) {
        Some((words, read)) => Err(refuse(StatusCode::FORBIDDEN, words, read)),
        None => Ok(()),
    }
}

/// Which page a read asks for: after a row id (a poll), before a time (scrolling back, the page's
/// `older`), or the newest (neither, or 0 for either). Both at once is refused: they ask for different pages.
fn page_of(after: Option<usize>, before: Option<usize>) -> Result<crate::relay::storage::Page, Response> {
    use crate::relay::storage::Page;
    match (after.filter(|&a| a > 0), before.filter(|&b| b > 0)) {
        (Some(_), Some(_)) => Err((StatusCode::BAD_REQUEST, Json(json!({ "error": "Ask for messages after a point or before one, not both." }))).into_response()),
        (Some(a), None) => Ok(Page::After(a as i64)),
        (None, Some(b)) => Ok(Page::Before(b as i64)),
        (None, None) => Ok(Page::Newest),
    }
}

/// A channel's messages (the page `after` or `before` asks for, the newest without either), at
/// most `limit` (200 at most), posted at or after `since`; for a visitor, without keys.
fn messages(db: &Storage, channel: &str, after: Option<usize>, before: Option<usize>, limit: Option<usize>, since: i64, visitor: bool) -> Response {
    let limit = limit.unwrap_or(50).min(200);
    let page = match page_of(after, before) {
        Ok(page) => page,
        Err(refusal) => return refusal,
    };
    match db.load_channel_page(channel, page, limit, since) {
        Ok(read) => {
            let messages = if visitor { read.messages.into_iter().map(for_visitors).collect() } else { read.messages };
            let older = read.older.map(|o| o.max(0) as usize);
            Json(MessagesResponse { messages, cursor: read.cursor.max(0) as usize, older }).into_response()
        }
        Err(e) => {
            tracing::error!("Failed to load messages: {e}");
            (StatusCode::SERVICE_UNAVAILABLE, Json(json!({ "error": "The messages could not be read just now." }))).into_response()
        }
    }
}

/// A line as a visitor gets it: no poster's key (a name is enough to follow a conversation; a key
/// ties a person across servers), and no signature either. A signature over the line's words is
/// checked against a key, so anyone holding a list of keys (another server's members, the key
/// cards) could try each one and find whose line it is: the key would be back in all but name.
fn for_visitors(mut msg: RelayMessage) -> RelayMessage {
    match &mut msg {
        RelayMessage::Chat { from, reply_to, signature, .. } => {
            from.clear();
            *signature = None;
            if let Some(r) = reply_to.as_mut() {
                r.from.clear();
            }
        }
        RelayMessage::FederatedChat { from_key, signature, .. } => {
            *from_key = None;
            *signature = None;
        }
        _ => {}
    }
    msg
}

/// GET /api/messages: an Anyone channel's posts since it opened, without keys (module docs).
pub async fn get_messages(State(state): State<Arc<RelayState>>, Query(q): Query<crate::relay::api::MessagesQuery>) -> Response {
    let channel = q.channel.as_deref().unwrap_or(humanity_protocol::chat_access::MAIN_CHANNEL);
    match open_to_visitors(&state.db, channel) {
        Ok((id, since)) => messages(&state.db, &id, q.after, q.before, q.limit, since, true),
        Err(refusal) => refusal,
    }
}

/// POST /api/messages: a member's signed read of a channel's history (module docs).
pub async fn post_messages(State(state): State<Arc<RelayState>>, Json(req): Json<SignedRead>) -> Response {
    let channel = req.channel.clone().unwrap_or_else(|| humanity_protocol::chat_access::MAIN_CHANNEL.to_string());
    if let Err(refusal) = signed_reader(&state, &req, "messages", &channel).await {
        return refusal;
    }
    messages(&state.db, &channel, req.after, req.before, req.limit, 0, false)
}

/// A channel's pins, those pinned from posts made at or after `since`.
fn pins(db: &Storage, channel: &str, since: i64, visitor: bool) -> Response {
    match db.get_pinned_messages(channel) {
        Ok(records) => {
            let pins = records
                .into_iter()
                .filter(|r| r.original_timestamp as i64 >= since)
                .map(|r| PinEntry {
                    from_key: if visitor { String::new() } else { r.from_key },
                    from_name: r.from_name,
                    content: r.content,
                    original_timestamp: r.original_timestamp,
                    pinned_by: if visitor { String::new() } else { r.pinned_by },
                    pinned_at: r.pinned_at,
                })
                .collect();
            Json(PinsResponse { pins }).into_response()
        }
        Err(e) => {
            tracing::error!("Failed to load pins: {e}");
            Json(PinsResponse { pins: vec![] }).into_response()
        }
    }
}

/// GET /api/pins: an Anyone channel's pins of posts made since it opened, without keys.
pub async fn get_pins(State(state): State<Arc<RelayState>>, Query(q): Query<crate::relay::api::PinsQuery>) -> Response {
    let channel = q.channel.as_deref().unwrap_or(humanity_protocol::chat_access::MAIN_CHANNEL);
    match open_to_visitors(&state.db, channel) {
        Ok((id, since)) => pins(&state.db, &id, since, true),
        Err(refusal) => refusal,
    }
}

/// POST /api/pins: a member's signed read of a channel's pins.
pub async fn post_pins(State(state): State<Arc<RelayState>>, Json(req): Json<SignedRead>) -> Response {
    let channel = req.channel.clone().unwrap_or_else(|| humanity_protocol::chat_access::MAIN_CHANNEL.to_string());
    if let Err(refusal) = signed_reader(&state, &req, "pins", &channel).await {
        return refusal;
    }
    pins(&state.db, &channel, 0, false)
}

/// A channel's reactions (at most `limit`, 1,000 at most), on posts made at or after `since`.
fn reactions(db: &Storage, channel: &str, limit: Option<usize>, since: i64, visitor: bool) -> Response {
    let limit = limit.unwrap_or(500).min(1000);
    match db.load_channel_reactions(channel, limit) {
        Ok(records) => {
            let reactions = records
                .into_iter()
                .filter(|r| r.target_timestamp as i64 >= since)
                .map(|r| ReactionEntry {
                    target_from: if visitor { String::new() } else { r.target_from },
                    target_timestamp: r.target_timestamp,
                    emoji: r.emoji,
                    reactor_key: if visitor { String::new() } else { r.reactor_key },
                    reactor_name: r.reactor_name,
                })
                .collect();
            Json(ReactionsResponse { reactions }).into_response()
        }
        Err(e) => {
            tracing::error!("Failed to load reactions: {e}");
            Json(ReactionsResponse { reactions: vec![] }).into_response()
        }
    }
}

/// GET /api/reactions: an Anyone channel's reactions on posts made since it opened, without keys.
pub async fn get_reactions(State(state): State<Arc<RelayState>>, Query(q): Query<crate::relay::api::ReactionsQuery>) -> Response {
    let channel = q.channel.as_deref().unwrap_or(humanity_protocol::chat_access::MAIN_CHANNEL);
    match open_to_visitors(&state.db, channel) {
        Ok((id, since)) => reactions(&state.db, &id, q.limit, since, true),
        Err(refusal) => refusal,
    }
}

/// POST /api/reactions: a member's signed read of a channel's reactions.
pub async fn post_reactions(State(state): State<Arc<RelayState>>, Json(req): Json<SignedRead>) -> Response {
    let channel = req.channel.clone().unwrap_or_else(|| humanity_protocol::chat_access::MAIN_CHANNEL.to_string());
    if let Err(refusal) = signed_reader(&state, &req, "reactions", &channel).await {
        return refusal;
    }
    reactions(&state.db, &channel, req.limit, 0, false)
}

/// GET /api/channels: the channels anyone may read, for the website's read-only view
/// (`web/chat/read.html`): each one's id, name, description, pinned text and heading, in the sidebar's order.
pub async fn get_channels(State(state): State<Arc<RelayState>>) -> Response {
    let channels: Vec<serde_json::Value> = state
        .db
        .list_channels()
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, _, _, read)| *read == ReadLevel::Anyone)
        .map(|(id, name, description, _)| {
            let (pinned, heading) = (state.db.channel_pinned_text(&id), state.db.channel_heading(&id));
            json!({ "id": id, "name": name, "description": description.unwrap_or_default(), "pinned_text": pinned, "heading": heading })
        })
        .collect();
    Json(json!({ "channels": channels })).into_response()
}

#[cfg(test)]
#[path = "chat_access_tests.rs"]
mod tests;
