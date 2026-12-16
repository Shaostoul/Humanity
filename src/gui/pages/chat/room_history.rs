//! A room's history, read from the server and merged into what the open channel shows: the read a
//! room gets when it is opened, when the app reconnects, and when the relay says this socket fell
//! behind (`resync`, BUG-466 (1), 2026-12-08). Its pump ([`pump`], moved here from engine/net_route.rs for
//! base service piece 1d) runs the read on a background thread and hands the answer here
//! ([`read_room`], [`take_room`]).
//!
//! WHY (BUG-466 (1)). The relay sends everything through one broadcast channel, and a socket that
//! falls behind it skips to the present (relay.rs `recv_skipping_lag`), so a room line, a reaction,
//! an edit or a pin can be skipped on the way. Nothing is lost (the relay keeps them), but until
//! this date the open room showed them only once it was opened again. Now the relay tells the
//! socket it skipped (`{"type":"resync"}`), and [`on_resync`] reads the open room again through the
//! very read a room gets when it is opened.
//!
//! THE MERGE ([`take_lines`]). Each line once, by who wrote it and its time (and its words for a
//! line bridged from another server, whose sender is that server). A line already shown stays where
//! it is, so a line being replied to or opened stays put; a line not shown yet goes in its place
//! among them, in the server's order (after the line the server lists before it), never just at the
//! bottom below lines that came later. A line whose words changed on the server takes them (an
//! edit that was skipped), except the line of mine being edited here. Reactions and pins are the
//! server's, read beside the lines ([`take_reactions`], [`take_pins`]).
//!
//! A GAP LONGER THAN ONE READ is said, never silent. One read brings the newest [`PAGE`] lines,
//! and the server has no way to ask for the lines before them. When the read is full, its oldest
//! line was not shown, and lines older than it were, the lines between were missed and cannot be
//! fetched: a line in the app's own voice (`chat.room_gap`) stands where they are missing.
//!
//! The website does the same (web/chat/app.js `catchUpRoom`, web/chat/chat-room-history.js).

use crate::gui::{ChatMessage, GuiState};
use serde_json::Value;

/// How many of a room's newest lines one read brings: when a room is opened, on a reconnect and on
/// a `resync`. (The website reads 100, web/chat/app.js `loadHistory`.)
pub(crate) const PAGE: usize = 50;

/// How many of a room's reactions one read asks for, as the website's channel-open read does
/// (web/chat/chat-messages.js `loadReactionsForChannel`). Fewer back means the answer is all of
/// them.
pub(crate) const REACTIONS: usize = 500;

/// The room's history, once per connection: asked on a worker thread with short timeouts (never
/// blocking a frame: the 2026-08-13 freeze fix), its answer merged into what is shown when it comes,
/// and asked again on the next connection. On the page state, so the game's frame and the base
/// service run the same fetch (moved from engine/net_route.rs `chat_history_pump`, base service rung
/// 1 piece 1d, 2026-12-15).
pub(crate) fn pump(gs: &mut GuiState) {
    if !gs.chat.history_fetched
        && gs.chat.ws_client.as_ref().map_or(false, |c| c.is_connected())
        && !gs.servers.server_url.is_empty()
        && gs.chat.history_rx.is_none()
    {
        gs.chat.history_fetched = true;
        let base_url = gs.servers.server_url.trim_end_matches('/').to_string();
        let Some(channel) = history_channel(gs) else {
            return; // history_fetched stays true; nothing to ask the server for here
        };
        // Signed as this member: a channel not open to Anyone is served only so (net/chat_read.rs).
        let keys = gs.identity.identity_keys.clone();
        let key = gs.profile.profile_public_key.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        gs.chat.history_rx = Some(rx);
        std::thread::spawn(move || {
            let agent = crate::net::http::config()
                .timeout_connect(Some(std::time::Duration::from_secs(4)))
                .timeout_global(Some(std::time::Duration::from_secs(8)))
                .build()
                .new_agent();
            // Its newest lines, reactions and pins (gui/pages/chat/room_history.rs, BUG-466 (1)).
            let result = read_room(&agent, &base_url, keys.as_ref(), &key, &channel);
            let _ = tx.send((channel, result));
            crate::net::ws_client::wake(); // a program that sleeps between events takes it now
        });
    }
    // Drain the background fetch (non-blocking; at most one in flight
    // thanks to the history_rx.is_none() gate above).
    let drained = match gs.chat.history_rx.as_ref().map(|rx| rx.try_recv()) {
        Some(Ok(pair)) => {
            gs.chat.history_rx = None;
            Some(pair)
        }
        Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
            gs.chat.history_rx = None;
            None
        }
        _ => None,
    };
    if let Some((channel, result)) = drained {
        match result {
            // Merged into what is shown: each line once, in its place, edits, reactions and pins
            // taken, a gap longer than one read marked (gui/pages/chat/room_history.rs).
            Ok(body) => take_room(gs, &channel, &body),
            Err(e) => log::warn!("Failed to fetch message history: {}", e),
        }
    }
    // Reset history_fetched when not connected so a NEW connection re-fetches.
    if gs.chat.ws_client.as_ref().map_or(true, |c| !c.is_connected()) {
        gs.chat.history_fetched = false;
    }
}

/// Chat history fetch + drain, one call per frame (extracted from the
/// lib.rs frame loop, 2026-08-13, alongside the freeze fix it carries).
///
/// The fetch runs on a BACKGROUND thread with short timeouts. The old
/// inline ureq call had no timeout and ran on the render thread; with the
/// relay unreachable, the OS connect timeout froze the whole app ~21 s per
/// reconnect cycle (the operator's "app froze while watching chat" report,
/// log-proven). The is_connected gate is honest now (ws_client::LinkState),
/// so this does not even spawn while the relay is dark.
/// The server room whose history the pump asks for, for the view that is open, or None.
///
/// Never a direct message, a P2P group or the scratchpad (`chat::is_private_channel`): their
/// history lives on this device, and asking `/api/messages?channel=dm:<key>` put who the person was
/// talking to into the server's request log, the very thing sealed-sender DMs keep from it
/// (found 2026-10-10: opening a DM, or reconnecting with one open, made that request).
///
/// A Commons view fetches the underlying room's history, but only when the ACTIVE server actually
/// carries the bridged room. A non-carrier's same-named local channel is a different room and must
/// not be pulled into the merged view (carrier history comes from the background fetch in
/// engine/bg_connections.rs instead). Here, not in engine/net_route.rs (its caller), because it
/// reads only the chat page's state, and gui code never reaches up into the engine (the crate
/// layers lint, 2026-12-08).
pub(crate) fn history_channel(gs: &GuiState) -> Option<String> {
    let active = gs.chat.chat_active_channel.as_str();
    if crate::gui::pages::chat::is_private_channel(active) {
        return None;
    }
    match crate::gui::pages::chat::commons_room_of(active) {
        Some(room) => gs.chat.chat_channels.iter().any(|c| c.id == room && c.federated).then(|| room.to_string()),
        None => Some(active.to_string()),
    }
}

/// The most lines the app keeps in memory: the live `chat` arm's bound (engine/frame_ws_poll.rs).
const KEPT: usize = 200;

/// `resync` from the relay (BUG-466 (1), the pump's arm in engine/frame_ws_poll.rs): this socket
/// skipped frames, room lines, reactions, edits and pins among them perhaps. The open room is read
/// again through the read it got when it was opened ([`pump`], which waits
/// for a read still on its way and then reads again). Nothing for a direct message, a group or the
/// scratch pad, whose history lives on this device (`history_channel`).
pub(crate) fn on_resync(gs: &mut GuiState) {
    if history_channel(gs).is_some() {
        gs.chat.history_fetched = false;
    }
}

/// Read room `channel` from the server at `base` (no trailing `/`): its newest [`PAGE`] lines
/// (net/chat_read.rs, signed as this member when a seed is given), then its reactions and pins,
/// in one answer for [`take_room`]: the lines' body with `reactions` and `pins` beside them, each
/// left out when its read failed (what is shown of it is then kept). Blocking: the pump's thread.
pub(crate) fn read_room(agent: &ureq::Agent, base: &str, keys: Option<&crate::net::keys::IdentityKeys>, key: &str, channel: &str) -> Result<String, String> {
    let body = crate::net::chat_read::fetch_history(agent, base, keys, key, channel, PAGE)?;
    let Ok(mut answer) = serde_json::from_str::<Value>(&body) else { return Ok(body) };
    if let Some(list) = read_more(agent, base, keys, key, "reactions", channel, Some(REACTIONS)).and_then(|v| v.get("reactions").cloned()) {
        answer["reactions"] = list;
    }
    if let Some(list) = read_more(agent, base, keys, key, "pins", channel, None).and_then(|v| v.get("pins").cloned()) {
        answer["pins"] = list;
    }
    Ok(answer.to_string())
}

/// A room's reactions or pins (`what`), read as chat_read.rs reads its lines: a member's signed
/// `POST` (the purpose names `what` and the room), or a visitor's `GET` without a seed. None when
/// the read failed in any way.
fn read_more(agent: &ureq::Agent, base: &str, keys: Option<&crate::net::keys::IdentityKeys>, key: &str, what: &str, channel: &str, limit: Option<usize>) -> Option<Value> {
    let url = format!("{base}/api/{what}");
    let answer = match keys {
        Some(keys) if !key.is_empty() => {
            let ts = crate::net::identity::next_request_timestamp();
            let purpose = humanity_protocol::chat_access::read_purpose(what, channel);
            let sig = keys.sign_request(base, &purpose, ts);
            let mut body = serde_json::json!({ "key": key, "timestamp": ts, "sig": sig, "channel": channel });
            if let Some(n) = limit {
                body["limit"] = n.into();
            }
            agent.post(&url).header("Content-Type", "application/json").send(&body.to_string())
        }
        _ => {
            let mut get = agent.get(&url).query("channel", channel);
            if let Some(n) = limit {
                get = get.query("limit", n.to_string());
            }
            get.call()
        }
    };
    let text = crate::net::http::text(answer.ok()?).ok()?;
    serde_json::from_str(&text).ok()
}

/// A room read's answer ([`read_room`]) for room `channel`, taken into what is shown: its lines
/// ([`take_lines`]), then its reactions and pins when they came.
pub(crate) fn take_room(gs: &mut GuiState, channel: &str, body: &str) {
    let Ok(answer) = serde_json::from_str::<Value>(body) else {
        log::warn!("Room history for #{channel}: not JSON");
        return;
    };
    let Some(lines) = answer.get("messages").and_then(Value::as_array) else { return };
    let added = take_lines(gs, channel, lines);
    log::info!("Room history for #{channel}: {} line(s) read, {added} new", lines.len());
    if let Some(list) = answer.get("reactions").and_then(Value::as_array) {
        take_reactions(gs, channel, list);
    }
    if let Some(list) = answer.get("pins").and_then(Value::as_array) {
        take_pins(gs, channel, list);
    }
}

/// One line of a read, as the live arms build it (frame_ws_poll.rs `chat`, and `federated_chat`,
/// whose sender is the server it came from and whose name carries that server's).
struct Row {
    sender_name: String,
    sender_key: String,
    content: String,
    ts: u64,
    channel: String,
    origin_server: String,
    reply_to: Option<crate::gui::ReplyContext>,
}

impl Row {
    fn of(msg: &Value) -> Row {
        let s = |k: &str| msg.get(k).and_then(Value::as_str);
        let federated = s("type") == Some("federated_chat");
        let origin_server = if federated { s("server_id").unwrap_or("").to_string() } else { String::new() };
        let (sender_name, sender_key) = if federated {
            (format!("{} ({})", s("from_name").unwrap_or("Anonymous"), s("server_name").unwrap_or("federated")), origin_server.clone())
        } else {
            (
                s("sender_name").or_else(|| s("from_name")).unwrap_or("Anonymous").to_string(),
                s("sender_key").or_else(|| s("from")).unwrap_or("").to_string(),
            )
        };
        // A reply's context, as the live arm reads it.
        let reply_to = msg.get("reply_to").and_then(|r| {
            Some(crate::gui::ReplyContext {
                sender_key: r.get("from")?.as_str()?.to_string(),
                sender_name: r.get("from_name")?.as_str()?.to_string(),
                preview: r.get("content")?.as_str()?.to_string(),
                timestamp_ms: r.get("timestamp")?.as_u64()?,
                ..Default::default()
            })
        });
        Row {
            sender_name,
            sender_key,
            content: s("content").unwrap_or("").to_string(),
            ts: msg.get("timestamp").and_then(Value::as_u64).unwrap_or(0),
            channel: s("channel").unwrap_or(humanity_protocol::chat_access::MAIN_CHANNEL).to_string(),
            origin_server,
            reply_to,
        }
    }

    /// Whether `m` is this line: the same sender and time, and for a bridged line the same words
    /// (several lines bridged from one server share its key as their sender).
    fn is(&self, m: &ChatMessage) -> bool {
        m.sender_key == self.sender_key && m.timestamp_ms == self.ts && (self.origin_server.is_empty() || m.content == self.content)
    }
}

/// The lines of a room read (`messages`, oldest first, the server's order), taken into
/// `gs.chat_messages` (module docs, THE MERGE and A GAP): each line once, a new one in its place,
/// an edit taken, my own line counted as posted, and the gap marked when the read cannot reach
/// back to what was shown. Returns how many lines were new here.
pub(crate) fn take_lines(gs: &mut GuiState, channel: &str, messages: &[Value]) -> usize {
    let me = gs.profile.profile_public_key.clone();
    let server = crate::gui::pages::chat::norm_server_url(&gs.servers.server_url);
    let rows: Vec<Row> = messages.iter().map(Row::of).collect();
    let gap = gap_before(gs, channel, &rows, messages.len());
    let editing = gs.chat.chat_edit_target.as_ref().map(|(ts, _)| *ts);
    let mut added = 0usize;
    // Where the line the server lists before this one is, once it is placed.
    let mut after: Option<usize> = None;
    for row in rows {
        if !me.is_empty() && row.sender_key == me {
            // My own line in the server's history: it was posted (chat/line_limit.rs), and its
            // copy is the one shown.
            crate::gui::pages::chat::line_limit::confirm(&mut gs.chat.chat_messages, &me, row.ts);
            gs.chat.chat_sent_timestamps.retain(|&t| t != row.ts);
        }
        if let Some(i) = gs.chat.chat_messages.iter().position(|m| row.is(m)) {
            let m = &mut gs.chat.chat_messages[i];
            // An edit skipped on the way: the server's words, on a member's line (never an app or a
            // server line, the edit arm's rule), and never on my line while I am editing it here.
            let mine_being_edited = row.sender_key == me && editing == Some(row.ts);
            if row.origin_server.is_empty() && m.origin.is_network() && m.content != row.content && !mine_being_edited {
                m.content = row.content;
            }
            after = Some(i);
            continue;
        }
        if row.content.is_empty() {
            continue; // nothing to show (the parked merge's rule)
        }
        // After the line the server lists before it (and after any line of the app's own, or of
        // mine not posted yet, from before it: the server never lists those, so only their time
        // places them), or, for the first new line, before the first line of this room newer than it.
        let at = match after {
            Some(i) => {
                let mut at = i + 1;
                while gs.chat.chat_messages.get(at).is_some_and(|m| (!m.origin.is_network() || m.send_state != crate::gui::pages::chat::line_limit::LineSend::Posted) && m.timestamp_ms <= row.ts) {
                    at += 1;
                }
                at
            }
            None => gs.chat.chat_messages.iter().position(|m| m.channel == row.channel && m.timestamp_ms > row.ts).unwrap_or(gs.chat.chat_messages.len()),
        };
        gs.chat.chat_messages.insert(
            at,
            ChatMessage {
                sender_name: row.sender_name,
                sender_key: row.sender_key,
                content: row.content,
                timestamp: crate::gui::pages::chat::format_timestamp(row.ts),
                timestamp_ms: row.ts,
                channel: row.channel,
                reply_to: row.reply_to,
                server: server.clone(),
                origin_server: row.origin_server,
                ..Default::default()
            },
        );
        after = Some(at);
        added += 1;
    }
    if let Some((first_sender, first_ts, first_words)) = gap {
        mark_gap(gs, channel, &server, &first_sender, first_ts, &first_words);
    }
    while gs.chat.chat_messages.len() > KEPT {
        gs.chat.chat_messages.remove(0);
    }
    added
}

/// Whether this read leaves a gap before it (module docs, A GAP): it is full (`asked` lines, the
/// most one read brings), its oldest line written by someone not blocked was not shown (a blocked
/// key's live line is never kept, engine/block.rs `screens_out`, so it says nothing), and a line of
/// this room someone posted is shown older than it. The line the gap stands before, when there is
/// one: its sender, time and words.
fn gap_before(gs: &GuiState, channel: &str, rows: &[Row], asked: usize) -> Option<(String, u64, String)> {
    if asked < PAGE {
        return None;
    }
    let first = rows.iter().find(|r| !crate::engine::block::is_blocked(gs, &r.sender_key))?;
    if gs.chat.chat_messages.iter().any(|m| first.is(m)) {
        return None;
    }
    let posted = crate::gui::pages::chat::line_limit::LineSend::Posted;
    let older_shown = gs.chat.chat_messages.iter().any(|m| {
        m.channel == channel && m.origin.is_network() && !m.sender_key.is_empty() && m.send_state == posted && m.timestamp_ms < first.ts
    });
    older_shown.then(|| (first.sender_key.clone(), first.ts, first.content.clone()))
}

/// The line in the app's own voice that stands where lines were missed (`chat.room_gap`), just
/// before the line the gap ends at; once, should the same gap be read again.
fn mark_gap(gs: &mut GuiState, channel: &str, server: &str, first_sender: &str, first_ts: u64, first_words: &str) {
    let Some(at) = gs.chat.chat_messages.iter().position(|m| m.sender_key == first_sender && m.timestamp_ms == first_ts && m.content == first_words) else { return };
    let voice = crate::gui::AppVoice::say(crate::voice_key!("chat.room_gap"), &[("count", crate::gui::Arg::Count(PAGE as u64))]);
    if at > 0 && gs.chat.chat_messages[at - 1].origin.voice().is_some_and(|v| v.key() == voice.key()) {
        return;
    }
    gs.chat.chat_messages.insert(at, crate::gui::app_row(voice, channel.to_string(), server.to_string(), first_ts));
}

/// The room's reactions as the server holds them (`reactions`: who reacted to which line with what,
/// newest first). When the answer holds them all (fewer than [`REACTIONS`]), each member's line of
/// the room shows exactly these, so a reaction taken back while this socket was behind is gone too;
/// when it may have been cut short, they are only added (the `reactions_sync` arm's rule), since a
/// line missing from it may still have some. A line bridged from another server is left as it is.
pub(crate) fn take_reactions(gs: &mut GuiState, channel: &str, list: &[Value]) {
    use std::collections::HashMap;
    let complete = list.len() < REACTIONS;
    let mut by_line: HashMap<(String, u64), HashMap<String, Vec<String>>> = HashMap::new();
    // Oldest first, so each emoji lists its reactors in the order they reacted.
    for r in list.iter().rev() {
        let s = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or("");
        let ts = r.get("target_timestamp").and_then(Value::as_u64).unwrap_or(0);
        let reactor = if s("reactor_key").is_empty() { s("from") } else { s("reactor_key") };
        if s("emoji").is_empty() || ts == 0 {
            continue;
        }
        let keys = by_line.entry((s("target_from").to_string(), ts)).or_default().entry(s("emoji").to_string()).or_default();
        if !keys.iter().any(|k| k == reactor) {
            keys.push(reactor.to_string());
        }
    }
    for m in gs.chat.chat_messages.iter_mut().filter(|m| m.channel == channel && m.origin.is_network() && m.origin_server.is_empty()) {
        match by_line.remove(&(m.sender_key.clone(), m.timestamp_ms)) {
            Some(held) if complete => m.reactions = held,
            Some(held) => {
                for (emoji, keys) in held {
                    let entry = m.reactions.entry(emoji).or_default();
                    for k in keys {
                        if !entry.contains(&k) {
                            entry.push(k);
                        }
                    }
                }
            }
            None if complete => m.reactions.clear(),
            None => {}
        }
    }
}

/// The room's pins as the server holds them: its pin list, whole (the `pins_sync` arm's rule).
pub(crate) fn take_pins(gs: &mut GuiState, channel: &str, list: &[Value]) {
    let pins = list
        .iter()
        .map(|p| {
            let s = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            let n = |k: &str| p.get(k).and_then(Value::as_u64).unwrap_or(0);
            crate::gui::ChatPin {
                from_key: s("from_key"),
                from_name: s("from_name"),
                content: s("content"),
                original_timestamp: n("original_timestamp"),
                pinned_by: s("pinned_by"),
                pinned_at: n("pinned_at"),
            }
        })
        .collect();
    gs.chat.chat_pins.insert(channel.to_string(), pins);
}

// Its tests drive the engine's frame arms end to end, so they live on the engine side of the
// layer: engine/room_history_tests.rs, declared in engine/frame_ws_poll.rs.
