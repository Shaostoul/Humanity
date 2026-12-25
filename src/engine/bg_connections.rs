//! Background relay connections pump (multi-connection stage 3).
//!
//! The active server lives in GuiState's legacy `ws_*` / `chat_*` fields and
//! is driven by the full router in lib.rs. Every OTHER saved server lives in
//! `GuiState.chat.connections` (see `ServerConnection`), and THIS pump keeps
//! those links alive: it dials saved servers that have no connection yet,
//! answers their identify challenges, stores incoming chat / federated chat
//! / DMs into the per-connection buffers (so unpark restores a current
//! picture, not a stale one), marks unread, and redials dropped links with
//! the same exponential backoff the active connection uses.
//!
//! Scope: this is deliberately a COMPACT router. Admin state (roles, bans,
//! server settings), tasks, listings, and voice are active-server
//! concerns; their pages refetch on demand after a switch, so those message
//! types are dropped here. Reply context on background chat lines is also
//! not parsed (the line lands, its reply banner does not); the full router
//! rebuilds it from history if the user ever needs it.

use crate::gui::GuiState;
use crate::gui::pages::chat::norm_server_url;
use crate::gui::pages::own_name;
use crate::net::mailbox_fetch::Live;

/// Per-frame tick: dial, drain, store, redial. `dt` drives the reconnect
/// countdown, matching the active connection's backoff behavior. The notices its messages raise go
/// in `notices`, for the program to hand to THE rule its own way (the game: engine/notify_act.rs;
/// the base service: src/base/notices.rs). On the page state alone (base service piece 1d), so the
/// base service keeps the same links.
pub(crate) fn pump_background_connections(gs: &mut GuiState, dt: f32, notices: &mut Vec<crate::notifications::Candidate>) {
    // Same gates as the active auto-connect: no identity, no sockets. A
    // random throwaway key would squat names on every saved server at once.
    if !gs.shell.onboarding_complete
        || gs.identity.identity_keys.is_none()
        || gs.profile.profile_public_key.is_empty()
    {
        return;
    }

    dial_missing_saved_servers(gs);

    // Drain every background socket first (only `ws` is borrowed), then
    // handle messages one at a time so handlers are free to borrow any
    // part of the state (decrypt helpers take the whole GuiState).
    let mut inbox: Vec<(usize, String)> = Vec::new();
    for (i, conn) in gs.chat.connections.iter_mut().enumerate() {
        if let Some(ws) = conn.ws.as_mut() {
            for m in ws.poll_messages() {
                inbox.push((i, m));
            }
        }
        link_frame(conn, dt);
    }
    for (ci, raw) in inbox {
        handle_bg_message(gs, ci, &raw, notices);
    }
    // Who this person writes with on each of them; and the notices that waited for a sender's name.
    let now = std::time::Instant::now();
    crate::engine::member_rows::pump_behind(gs, now);
    notices.extend(crate::engine::member_rows::named_by_now(gs, now));

    pump_carrier_history(gs);
    // Each signed-in server's federation list: which of my servers a Commons room may merge.
    crate::gui::pages::chat::pump_federation_links(gs);
    // A Commons view whose room fewer than two of my servers bridge now is left (BUG-553): checked
    // every frame, after the lists and links of this one, so a switch, a deleted room and an unlink
    // all end the same way, in the Chat page and in the chat box alike.
    crate::gui::pages::chat::leave_if_unbridged(gs);
    redial_dropped(gs);
}

/// One frame of a background link's own life once its messages are read: a dropped link's
/// countdown runs, and a socket that dropped is let go with the countdown armed (its delay
/// doubling, to a minute). A link the person closed (`manually_disconnected`: a Disconnect
/// before the switch, an erase, a refused sign-in) is neither counted down nor armed: it stays
/// closed. Counting down before the drop check, as before: the two never meet in one frame
/// (one needs no socket, the other a socket), so reading the messages first changes nothing.
pub(crate) fn link_frame(conn: &mut crate::gui::ServerConnection, dt: f32) {
    if conn.ws.is_none() && !conn.manually_disconnected && conn.reconnect_timer > 0.0 {
        conn.reconnect_timer -= dt;
    }
    if conn.ws.as_ref().map_or(false, |w| w.is_dropped()) {
        conn.ws = None;
        conn.identified = false;
        conn.status = humanity_core::i18n::t("chat.disconnected").to_string();
        if !conn.manually_disconnected {
            conn.reconnect_timer = conn.reconnect_delay;
            conn.reconnect_delay = (conn.reconnect_delay * 2.0).min(60.0);
        }
    }
}

/// Whether `redial_dropped` dials this background link again this frame: no socket, not closed
/// by the person, its countdown run out.
pub(crate) fn redial_due(conn: &crate::gui::ServerConnection) -> bool {
    conn.ws.is_none() && !conn.manually_disconnected && conn.reconnect_timer <= 0.0 && !conn.url.is_empty()
}

/// One-at-a-time REST history fetch for background carriers' federated
/// channels: drain a finished fetch into the connection's buffer, then
/// start the next queued channel. Same worker-thread + mpsc + short-timeout
/// shape as gui/pages/chat/room_history.rs `pump` (never blocks a frame).
fn pump_carrier_history(gs: &mut GuiState) {
    let my_key = gs.profile.profile_public_key.clone();
    let keys = gs.identity.identity_keys.clone();
    for conn in gs.chat.connections.iter_mut() {
        // Drain a finished fetch.
        let mut done = false;
        if let Some(rx) = conn.history_rx.as_ref() {
            match rx.try_recv() {
                Ok((_channel, Ok(body))) => {
                    merge_history_into(conn, &body, &my_key);
                    done = true;
                }
                Ok((channel, Err(e))) => {
                    log::warn!("bg history fetch {}#{} failed: {}", conn.url, channel, e);
                    done = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => done = true,
            }
        }
        if done {
            conn.history_rx = None;
        }
        // Start the next queued channel.
        if conn.history_rx.is_none() {
            if let Some(channel) = conn.history_queue.pop() {
                let base = conn.display_url.trim_end_matches('/').to_string();
                // Signed as this member: a channel not open to Anyone is served only so (net/chat_read.rs).
                let (keys, key) = (keys.clone(), my_key.clone());
                let (tx, rx) = std::sync::mpsc::channel();
                conn.history_rx = Some(rx);
                std::thread::spawn(move || {
                    let agent = crate::net::http::agent_within(std::time::Duration::from_secs(8));
                    let result = crate::net::chat_read::fetch_history(&agent, &base, keys.as_ref(), &key, &channel, 50, None);
                    let _ = tx.send((channel, result));
                    crate::net::ws_client::wake(); // a program that sleeps between events takes it now
                });
            }
        }
    }
}

/// Merge a /api/messages body into a background connection's buffer,
/// rebuilding federated rows EXACTLY like the live arm (name suffix,
/// origin_server, server_id as sender key) and deduplicating against
/// what the connection already holds.
fn merge_history_into(conn: &mut crate::gui::ServerConnection, body: &str, my_key: &str) {
    let Ok(data) = serde_json::from_str::<serde_json::Value>(body) else {
        return;
    };
    let Some(messages) = data.get("messages").and_then(|v| v.as_array()) else {
        return;
    };
    for msg in messages {
        let is_federated = msg.get("type").and_then(|v| v.as_str()) == Some("federated_chat");
        let origin_server = if is_federated {
            msg.get("server_id").and_then(|v| v.as_str()).unwrap_or("").to_string()
        } else {
            String::new()
        };
        let sender_name = if is_federated {
            let from = msg.get("from_name").and_then(|v| v.as_str()).unwrap_or("Anonymous");
            let sname = msg.get("server_name").and_then(|v| v.as_str()).unwrap_or("federated");
            format!("{} ({})", from, sname)
        } else {
            msg.get("sender_name")
                .or_else(|| msg.get("from_name"))
                .and_then(|v| v.as_str())
                .unwrap_or("Anonymous")
                .to_string()
        };
        let sender_key = if is_federated {
            origin_server.clone()
        } else {
            msg.get("sender_key")
                .or_else(|| msg.get("from"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        let content = msg.get("content").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let timestamp = msg.get("timestamp").and_then(|v| v.as_u64()).unwrap_or(0);
        let channel = msg
            .get("channel")
            .and_then(|v| v.as_str())
            .unwrap_or(humanity_protocol::chat_access::MAIN_CHANNEL)
            .to_string();
        if content.is_empty() {
            continue;
        }
        // Our own line already echoed on this connection.
        if !my_key.is_empty() && sender_key == my_key && conn.sent_timestamps.contains(&timestamp)
        {
            continue;
        }
        // Dedup against live lines already buffered (federated needs
        // content in the key: sender_key is the origin server for those).
        if conn.messages.iter().any(|m| {
            m.sender_key == sender_key
                && m.timestamp_ms == timestamp
                && (!is_federated || m.content == content)
        }) {
            continue;
        }
        conn.messages.push(crate::gui::ChatMessage {
            sender_name,
            sender_key,
            content,
            timestamp: crate::gui::pages::chat::format_timestamp(timestamp),
            timestamp_ms: timestamp,
            channel,
            server: conn.url.clone(),
            origin_server,
            ..Default::default()
        });
    }
    // History lands after live lines: restore chronological order for the
    // per-channel render (the vec order IS the display order).
    conn.messages.sort_by_key(|m| m.timestamp_ms);
    while conn.messages.len() > 200 {
        conn.messages.remove(0);
    }
}

/// Open a background connection to ONE saved server that has none yet.
/// One dial per identify-handshake keeps a long server list from
/// stampeding the network (and the relays' rate limits) at startup.
fn dial_missing_saved_servers(gs: &mut GuiState) {
    // None until a server is chosen this session: after a restart with no server the saved
    // servers wait for Connect (BUG-160; the decision, tested, is in gui/connections.rs).
    if !gs.may_dial_saved_servers() {
        return;
    }
    // Exclude BOTH the connected URL and the intended one (server_url):
    // at boot the active auto-connect may not have fired yet, and dialing
    // its server here first would race it into a duplicate connection.
    let active = norm_server_url(&gs.chat.connected_server_url);
    let intended = norm_server_url(&gs.servers.server_url);
    let existing: std::collections::HashSet<String> =
        gs.chat.connections.iter().map(|c| c.url.clone()).collect();
    // Dial EVERY missing server in one pass (each socket handshakes on its
    // own thread), so the sidebar settles in a single wave instead of
    // servers popping in one by one -- the operator's boot-churn report.
    // Server lists are a handful of entries; no stampede to throttle.
    let targets: Vec<String> = gs
        .chat.chat_servers
        .iter()
        .map(|s| s.url.clone())
        .filter(|u| {
            let n = norm_server_url(u);
            !n.is_empty() && n != active && n != intended && !existing.contains(&n)
        })
        .collect();
    if targets.is_empty() {
        return;
    }
    let pubkey = gs.profile.profile_public_key.clone();
    let card = gs.identity.own_key_card.clone();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for url in targets {
        let n = norm_server_url(&url);
        if !seen.insert(n.clone()) {
            continue; // duplicate saved entry for the same server
        }
        if let Some(closed) = erased_link(gs, &url) {
            gs.chat.connections.push(closed);
            continue;
        }
        let ws_url = crate::gui::pages::chat::derive_ws_url(&url);
        log::info!("Background connect: dialing saved server {url}");
        let name = own_name::offered(gs, &url);
        gs.chat.connections.push(crate::gui::ServerConnection {
            url: n,
            display_url: url.trim().to_string(),
            ws: Some(crate::net::ws_client::WsClient::connect_with_key_card(
                &ws_url, &name, &pubkey, &card,
            )),
            status: humanity_core::i18n::t("chat.left_panel.connecting").to_string(),
            reconnect_delay: 5.0,
            active_channel: humanity_protocol::chat_access::MAIN_CHANNEL.to_string(),
            ..Default::default()
        });
    }
}

/// A saved server whose account this identity erased (BUG-135), as the closed link it is
/// listed as instead of being dialed: clicking its row then opens the Chat page's Connect,
/// which says first what connecting there does. Dialing it would sign up again by itself.
/// None for every other server (it is dialed). Pure.
pub(crate) fn erased_link(gui: &crate::gui::GuiState, url: &str) -> Option<crate::gui::ServerConnection> {
    gui.account_erased_here(url).then(|| crate::gui::ServerConnection {
        url: norm_server_url(url),
        display_url: url.trim().to_string(),
        status: humanity_core::i18n::t("chat.disconnected").to_string(),
        manually_disconnected: true,
        reconnect_delay: 5.0,
        active_channel: humanity_protocol::chat_access::MAIN_CHANNEL.to_string(),
        ..Default::default()
    })
}

/// Redial dropped background links whose backoff countdown expired.
fn redial_dropped(gs: &mut GuiState) {
    let pubkey = gs.profile.profile_public_key.clone();
    let card = gs.identity.own_key_card.clone();
    for ci in 0..gs.chat.connections.len() {
        if redial_due(&gs.chat.connections[ci]) {
            let name = own_name::offered(gs, &gs.chat.connections[ci].url);
            let conn = &mut gs.chat.connections[ci];
            let ws_url = crate::gui::pages::chat::derive_ws_url(&conn.display_url);
            log::info!(
                "Background reconnect: {} (attempt {})",
                conn.url,
                conn.reconnect_attempts + 1
            );
            conn.ws = Some(crate::net::ws_client::WsClient::connect_with_key_card(
                &ws_url, &name, &pubkey, &card,
            ));
            conn.identified = false;
            conn.status = humanity_core::i18n::t("chat.status.retrying").to_string();
            conn.reconnect_attempts += 1;
            conn.rate_limited = false;
            // Re-arm so a failed attempt waits out the (doubled) delay
            // instead of retrying every frame.
            conn.reconnect_timer = conn.reconnect_delay;
        }
    }
}

/// Load the per-(identity, server) DM store for a parked connection.
/// On-demand — no cached handle on the connection struct: DM events are
/// rare, the file is small, and only the ACTIVE server keeps a cached
/// store on GuiState. What a block took back since it was last open goes first (engine/block.rs
/// `catch_up`).
fn bg_dm_store(gs: &GuiState, ci: usize) -> Option<crate::net::dm_store::DmStore> {
    let keys = gs.identity.identity_keys.as_ref()?;
    if gs.profile.profile_public_key.is_empty() {
        return None;
    }
    let conn = gs.chat.connections.get(ci)?;
    let mut store = crate::net::dm_store::DmStore::load(keys, &gs.profile.profile_public_key, &conn.url);
    crate::engine::block::catch_up(gs, &mut store);
    Some(store)
}

/// The latest date of anything given `key` on a server we are parked on (`DmStore::given_at`).
pub(crate) fn given_at(gs: &GuiState, key: &str) -> u64 {
    (0..gs.chat.connections.len()).filter_map(|ci| bg_dm_store(gs, ci)).map(|s| s.given_at(key)).max().unwrap_or(0)
}

/// "Who can reach me" (step B, 2026-10-09) on a parked server's store: a contact request is
/// listed there (its pass checked, engine/reach.rs `contact_request_in`), and a DM our settings
/// there would refuse is listed in its place, name only. True when the DM was taken either way,
/// so the caller stores nothing as a message.
///
/// Block (step C, 2026-10-09) first: anything from a key we blocked is dropped before it is listed
/// or stored.
fn bg_screen(gs: &mut GuiState, store: &mut crate::net::dm_store::DmStore, inner: &crate::net::dm_pq::DmInner) -> bool {
    if crate::engine::block::screens_dm_parked(gs, store, inner) {
        return true;
    }
    // 10n: a choice note to ourselves is applied to that server's choice and passes, never shown.
    if crate::engine::choice::screens_dm_parked(gs, store, inner) {
        return true;
    }
    // Notifications rung 3: an always-allow note to ourselves (the list is the identity's).
    if crate::engine::quiet_allow::screens_dm(gs, inner) {
        return true;
    }
    // Tasks of my own: a note to myself (my tasks are the identity's, not a server's).
    if crate::engine::mine_tasks::screens_dm(gs, inner) {
        return true;
    }
    // My own events (rung 3b): a note to myself (my events are the identity's, not a server's).
    if crate::engine::calendar_notes::screens_dm(gs, inner) {
        return true;
    }
    // Synced folders: a note to myself (the folders are the identity's, not a server's).
    if crate::engine::synced_folders::screens_dm(gs, inner) {
        return true;
    }
    // Organisations (rung 2): the logs are the identity's, so a note by way of a parked server counts.
    if crate::engine::org_mail::screens_dm(gs, inner) {
        return true;
    }
    if crate::engine::dm::ingest_control_parked(gs, store, inner) {
        return true;
    }
    // Ship homes 5b: a household permit note is kept in, or listed as given in, that server's
    // store (engine/household.rs), never stored or shown as a message.
    if crate::engine::household::screens_dm_parked(gs, store, inner) {
        return true;
    }
    if inner.text.starts_with(crate::net::reach::CONTACT_REQUEST_MARKER) {
        // The protected setup is the device's, so it holds on a parked server too (10h).
        let may_complete = gs.chat.protected.setup.pass_allowed(&inner.from);
        crate::engine::reach::contact_request_in(store, &gs.profile.profile_public_key, inner, may_complete);
        return true;
    }
    // A report about a group (10j) waits in that server's store, checked once it is the active one.
    if crate::net::group_report::is_report_text(&inner.text) {
        crate::engine::group_report::take_into(store, &gs.profile.profile_public_key, inner);
        return true;
    }
    if crate::engine::reach::file_if_refused_in(store, inner) {
        return true;
    }
    // A file offer, answer or cancel (files-showcase.md, answer 10) goes into that server's records.
    crate::engine::file_transfer::screens_dm_parked(gs, store, inner) || crate::net::dm_pq::is_unknown_note(inner)
}

/// Fold one verified sealed-sender DM into a parked connection's sidebar
/// entry + message buffer (so unpark restores a current picture).
fn bg_apply_dm(
    gs: &mut GuiState,
    ci: usize,
    inner: &crate::net::dm_pq::DmInner,
    is_from_me: bool,
) {
    let partner = if is_from_me { inner.to.clone() } else { inner.from.clone() };
    if partner.is_empty() {
        return;
    }
    // Resolve a display name from the parked server's roster.
    let display = {
        let conn = &gs.chat.connections[ci];
        conn.users
            .iter()
            .find(|u| u.public_key == partner)
            .map(|u| u.name.clone())
            .filter(|n| !n.is_empty() && n != "Anonymous")
            .unwrap_or_else(|| partner.chars().take(8).collect())
    };
    let sender_display = if is_from_me {
        if gs.profile.user_name.is_empty() {
            humanity_core::i18n::t("chat_find.you").to_string()
        } else {
            gs.profile.user_name.clone()
        }
    } else {
        display.clone()
    };
    let preview = if is_from_me {
        humanity_core::i18n::tf("chat.dm_web.preview_you", &[("text", &inner.text)])
    } else {
        inner.text.clone()
    };
    let ts_str = crate::gui::pages::chat::format_timestamp(inner.ts);
    let conn = &mut gs.chat.connections[ci];
    if let Some(d) = conn.dms.iter_mut().find(|d| d.user_key == partner) {
        d.last_message = preview;
        d.timestamp = ts_str.clone();
        if !is_from_me {
            d.unread = true;
        }
    } else {
        conn.dms.push(crate::gui::ChatDm {
            user_name: display,
            user_key: partner.clone(),
            last_message: preview,
            timestamp: ts_str.clone(),
            unread: !is_from_me,
        });
    }
    conn.messages.push(crate::gui::ChatMessage {
        sender_name: sender_display,
        sender_key: inner.from.clone(),
        content: inner.text.clone(),
        timestamp: ts_str,
        timestamp_ms: inner.ts,
        channel: format!("dm:{}", partner),
        server: conn.url.clone(),
        ..Default::default()
    });
    while conn.messages.len() > 200 {
        conn.messages.remove(0);
    }
}

/// Send a parked server's mailbox fetch, once per connection (its channel list arm), from its
/// store's read position, with a fresh ref (10o O1).
pub(crate) fn bg_begin_fetch(gs: &mut GuiState, ci: usize) {
    let after_id = bg_dm_store(gs, ci).map(|s| s.high_water()).unwrap_or(0);
    let conn = &mut gs.chat.connections[ci];
    let Some(ws) = conn.ws.as_ref() else { return };
    if let Some(frame) = conn.mailbox.begin(after_id) {
        ws.send(&frame.to_string());
    }
}

/// Fetch a parked server's mailbox again from `after_id`, its store's read position, because a
/// live DM there skipped numbers (BUG-466, `Live::Fetch`) or that relay said this link skipped
/// frames (`bg_resync`); engine/mailbox.rs `fetch_again` is the server we are on. Its pages
/// (`bg_dm_batch`) bring the skipped rows and move the position.
fn bg_fetch_again(gs: &mut GuiState, ci: usize, after_id: i64) {
    let Some(conn) = gs.chat.connections.get_mut(ci) else { return };
    let Some(ws) = conn.ws.as_ref() else { return };
    if let Some(frame) = conn.mailbox.again(after_id) {
        ws.send(&frame.to_string());
    }
}

/// `resync` from a parked server (BUG-466): that relay skipped frames this link fell behind on, a
/// live DM or a page of its mailbox fetch perhaps among them (the last DM too, which no later one
/// would reveal). Its mailbox is fetched again from its store's read position (`bg_fetch_again`;
/// nothing before its first fetch began). Nothing waits for an answer on a parked link: the
/// passes, the outbox and organisation notes go only on the server we are on.
///
/// The lines it keeps of its bridged rooms (its federated channels, for the Commons view) may have
/// lost a skipped line too (BUG-466 (1)): once their first read was asked for, each is read again
/// (`pump_carrier_history`), and `merge_history_into` keeps each line once, in time order.
pub(crate) fn bg_resync(gs: &mut GuiState, ci: usize) {
    if let Some(conn) = gs.chat.connections.get_mut(ci).filter(|c| c.history_fetched) {
        let rooms: Vec<String> = conn.channels.iter().filter(|c| c.federated).map(|c| c.id.clone()).collect();
        for room in rooms {
            if !conn.history_queue.contains(&room) {
                conn.history_queue.push(room);
            }
        }
    }
    let Some(after_id) = bg_dm_store(gs, ci).map(|s| s.high_water()) else { return };
    bg_fetch_again(gs, ci, after_id);
}

/// A live `dm_new` on a parked server: no sender on the wire, so it is opened with our key and
/// only the verified inner is trusted; screened (`bg_screen`), stored in that server's store and
/// folded into its parked sidebar. It moves that store's read position only once this
/// connection's own fetch is done (10o O1), so a backlog is never skipped, and only when it is the
/// very next number (BUG-466): one past that means rows between were skipped on the way, so that
/// mailbox is fetched again from the read position (`bg_fetch_again`). A message newly taken
/// in comes back as a notification candidate for the rule (engine/notify.rs): a person is a
/// person, whichever relay carried them. So does a sender newly listed under that server's
/// Requests (a contact request, rung 2).
pub(crate) fn bg_dm_new(gs: &mut GuiState, ci: usize, val: &serde_json::Value) -> Option<crate::notifications::Candidate> {
    let mail_id = val.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
    let raw_env = val.get("content").and_then(|v| v.as_str()).unwrap_or("");
    if raw_env.is_empty() {
        return None;
    }
    // Door mail (engine/org_door.rs) is taken or dropped there, whichever relay carried it.
    let door = crate::engine::org_door::door_item(gs, val);
    let mut store = bg_dm_store(gs, ci)?;
    let live = gs.chat.connections.get(ci).map_or(Live::Hold, |c| c.mailbox.live(mail_id, store.high_water()));
    let mut fresh = None;
    let mut newly_requested = None;
    match (!door).then(|| crate::engine::dm::open_verify_dm(raw_env, gs)) {
        None => {}
        // Step B: a contact request, or a DM our settings there would refuse, goes to that
        // server's Requests and is never stored as a message (nor is a note to ourselves).
        Some(Ok(inner)) => {
            let listed_before = crate::engine::notify::requested(Some(&store), &inner.from);
            if !bg_screen(gs, &mut store, &inner) && store.insert(&inner) {
                fresh = Some(inner);
            } else if !listed_before && crate::engine::notify::requested(Some(&store), &inner.from) {
                // Newly listed under Requests by this live DM: a candidate (rung 2).
                newly_requested = Some(inner.from);
            }
        }
        // Not ours, or spoofed: dropped. Once the fetch is done the read position still moves
        // past it, so a poison envelope cannot wedge fetches.
        Some(Err(e)) => log::warn!("Parked-server DM envelope {mail_id} dropped: {e}"),
    }
    gs.chat.orgs_page.flush_store(); // an organisation note is kept before it counts as read (BUG-494)
    if live == Live::Move {
        store.set_high_water(mail_id);
    }
    store.save();
    if live == Live::Fetch {
        bg_fetch_again(gs, ci, store.high_water());
    }
    let server = gs.chat.connections.get(ci).map(|c| c.url.clone()).unwrap_or_default();
    if let Some(from) = newly_requested {
        return Some(crate::engine::notify::contact_request(gs, &server, &from));
    }
    // A live organisation note's line or news (rung 3g, engine/org_chat.rs).
    let heard = crate::engine::org_chat::take_heard(gs);
    let Some(inner) = fresh else { return heard }; // taken, or a duplicate (an echo, a refetch)
    let is_from_me = inner.from == gs.profile.profile_public_key;
    bg_apply_dm(gs, ci, &inner, is_from_me);
    // A notification candidate (engine/notify.rs); the rule drops my own.
    Some(crate::engine::notify::dm(gs, &server, &inner))
}

/// A `dm_batch` page on a parked server. One carrying another ref, or none, is another of my
/// devices' page and is ignored entirely (10o O1). One of ours fills that server's store, moves
/// its read position to the page's last id and rebuilds the parked sidebar; then the next page is
/// asked for from there, or, on the last, the mailbox counts as read, so once this server is the
/// active one its pass sweep may run (10n N7, carried by unpark).
pub(crate) fn bg_dm_batch(gs: &mut GuiState, ci: usize, val: &serde_json::Value) {
    let Some(page) = gs.chat.connections.get_mut(ci).map(|c| c.mailbox.page(val)) else { return };
    let crate::net::mailbox_fetch::Page::Own { last_id, next, read } = page else { return };
    let Some(mut store) = bg_dm_store(gs, ci) else { return };
    let mut fresh: Vec<crate::net::dm_pq::DmInner> = Vec::new();
    for m in val.get("messages").and_then(|v| v.as_array()).into_iter().flatten() {
        let raw = m.get("content").and_then(|v| v.as_str()).unwrap_or("");
        if raw.is_empty() || crate::engine::org_door::door_item(gs, m) {
            continue;
        }
        if let Ok(inner) = crate::engine::dm::open_verify_dm(raw, gs) {
            // Step B: a contact request, or a DM our settings there would refuse, goes to that
            // server's Requests instead.
            if !bg_screen(gs, &mut store, &inner) && store.insert(&inner) {
                fresh.push(inner);
            }
        }
    }
    gs.chat.orgs_page.flush_store(); // the page's organisation notes are kept before it counts as read (BUG-494)
    crate::engine::org_chat::drop_heard(gs); // a page's lines show as unread and ring nothing (rung 3g)
    store.set_high_water(last_id);
    store.save();
    let me = gs.profile.profile_public_key.clone();
    for inner in &fresh {
        bg_apply_dm(gs, ci, inner, inner.from == me);
    }
    let conn = &mut gs.chat.connections[ci];
    if let (Some(next), Some(ws)) = (next, conn.ws.as_ref()) {
        ws.send(&next.to_string());
    }
    if read {
        conn.mailbox.finish();
    }
}

/// The compact per-message router for background connections. A notice a message raises goes in
/// `notices`.
fn handle_bg_message(gs: &mut GuiState, ci: usize, raw: &str, notices: &mut Vec<crate::notifications::Candidate>) {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return;
    };
    if ci >= gs.chat.connections.len() {
        return;
    }
    gs.chat.connections[ci].msgs_in += 1;
    match val.get("type").and_then(|v| v.as_str()) {
        Some("identify_challenge") => {
            // The same sign-in proof as the active connection's (frame_ws_poll.rs), signed for the
            // address THIS connection opened (net::identity::identify_response, 2026-11-21): a server
            // that passes another server's challenge through gets a proof naming itself.
            let nonce = val.get("nonce").and_then(|v| v.as_str()).unwrap_or("");
            let Some(keys) = gs.identity.identity_keys.as_ref() else {
                return;
            };
            if let Some(ws) = gs.chat.connections[ci].ws.as_ref() {
                match keys.identify_response(ws.server_url(), nonce, &gs.profile.profile_public_key) {
                    // A busy server's puzzle is solved quietly here: a background connection has no card.
                    Ok(response) => ws.answer_challenge(&response, &val),
                    Err(why) => log::warn!("background connection: identify_challenge not signed: {why}"),
                }
            }
        }
        Some("peer_list") => {
            // First post-bind message: the handshake is complete.
            let users = parse_users(val.get("peers"), gs);
            // A new sign-in: this server's own copy from before may be stale; the fresh one follows.
            if !gs.chat.connections[ci].identified {
                let url = gs.chat.connections[ci].url.clone();
                gs.profile.own_profile.copies.remove(&url);
            }
            let conn = &mut gs.chat.connections[ci];
            conn.identified = true;
            conn.status = humanity_core::i18n::t("chat.connected").to_string();
            conn.reconnect_attempts = 0;
            conn.reconnect_delay = 5.0;
            conn.rate_limited = false;
            conn.users = users;
            conn.members = Default::default();
            log::info!("Background connect: {} identified", conn.url);
        }
        Some("members") => crate::engine::member_rows::on_members_of(gs, ci, &val),
        Some("channel_list") => {
            let Some(channels) = val.get("channels").and_then(|v| v.as_array()) else {
                return;
            };
            let url = gs.chat.connections[ci].url.clone();
            crate::engine::block::on_signed_in(gs, &url);
            let conn = &mut gs.chat.connections[ci];
            // Preserve unread marks across rebuilds, same as the active arm.
            let unread_ids: std::collections::HashSet<String> = conn
                .channels
                .iter()
                .filter(|c| c.unread)
                .map(|c| c.id.clone())
                .collect();
            conn.channels.clear();
            for ch in channels {
                let id = ch
                    .get("id")
                    .or_else(|| ch.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or(humanity_protocol::chat_access::MAIN_CHANNEL)
                    .to_string();
                conn.channels.push(crate::gui::ChatChannel {
                    name: ch.get("name").and_then(|v| v.as_str()).unwrap_or(&id).to_string(),
                    description: ch
                        .get("description")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    heading: ch.get("heading").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    voice_enabled: ch.get("voice_enabled").and_then(|v| v.as_bool()).unwrap_or(true),
                    read_level: humanity_protocol::chat_access::ReadLevel::from_stored(ch.get("read_level").and_then(|v| v.as_str()).unwrap_or("")),
                    post_level: humanity_protocol::chat_access::PostLevel::from_stored(ch.get("post_level").and_then(|v| v.as_str()).unwrap_or("")),
                    federated: ch.get("federated").and_then(|v| v.as_bool()).unwrap_or(false),
                    local_only: ch.get("local_only").and_then(|v| v.as_bool()).unwrap_or(false),
                    // The room's own longest line (GitHub #85); 0 when it has none.
                    max_chars: ch.get("max_chars").and_then(|v| v.as_u64()).map_or(0, |n| n.min(humanity_protocol::chat_access::CHANNEL_LINE_CEILING as u64) as u32),
                    pinned_text: ch.get("pinned_text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    keep_minutes: ch.get("keep_minutes").and_then(|v| v.as_i64()).and_then(humanity_protocol::keep_time::room_time),
                    unread: unread_ids.contains(&id),
                    id,
                    ..Default::default()
                });
            }
            // Arm the one-time history fetch for this server's FEDERATED
            // channels, so Commons rooms have depth from every carrier
            // without the user ever visiting it. Drained one channel per
            // in-flight fetch by the pump below.
            if !conn.history_fetched {
                conn.history_fetched = true;
                conn.history_queue = conn
                    .channels
                    .iter()
                    .filter(|c| c.federated)
                    .map(|c| c.id.clone())
                    .collect();
                // Sealed-sender DMs: channel_list only arrives on a bound
                // socket, so fetch this parked server's mailbox too, with a
                // fresh ref (10o O1). The high-water mark lives in the
                // per-server local store; its sweep waits for the last page.
                bg_begin_fetch(gs, ci);
            }
        }
        Some("chat") => {
            let sender_key = val.get("from").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let sender_name = val
                .get("from_name")
                .and_then(|v| v.as_str())
                .unwrap_or("Anonymous")
                .to_string();
            let content = val.get("content").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let ts = val.get("timestamp").and_then(|v| v.as_u64()).unwrap_or(0);
            let channel = val
                .get("channel")
                .and_then(|v| v.as_str())
                .unwrap_or(humanity_protocol::chat_access::MAIN_CHANNEL)
                .to_string();
            // Someone we blocked (step C): no unread dot, and nothing kept to draw.
            if content.is_empty() || crate::engine::block::is_blocked(gs, &sender_key) {
                return;
            }
            // The open Commons view of this room counts as "on screen":
            // don't light unread for a conversation the user is watching.
            let room_open = crate::gui::pages::chat::commons_room_of(
                &gs.chat.chat_active_channel,
            ) == Some(channel.as_str());
            let conn = &mut gs.chat.connections[ci];
            // Our own echo from a session on this server before it was
            // parked: the sent-timestamps list rode along into the park.
            // A Commons line sent through this carrier is posted ("Sending..." goes, line_limit.rs).
            if sender_key == gs.profile.profile_public_key {
                crate::gui::pages::chat::line_limit::confirm(&mut conn.messages, &sender_key, ts);
            }
            if sender_key == gs.profile.profile_public_key
                && conn.sent_timestamps.contains(&ts)
            {
                return;
            }
            if !room_open {
                if let Some(c) = conn.channels.iter_mut().find(|c| c.id == channel) {
                    c.unread = true;
                }
            }
            let url = conn.url.clone();
            let my_name = own_name::on_link(gs, ci);
            // A live line to the notification rule (engine/notify.rs): a mention of me (by the name
            // I signed in with here), a reply to a line of mine (rung 2: the replied-to line's
            // author, `reply_to.from`), or an ordinary line for a room set to every line; the rule
            // drops a muted server.
            let reply_from = val.get("reply_to").and_then(|r| r.get("from")).and_then(|f| f.as_str());
            let notice = crate::engine::notify::room_line(gs, &url, &my_name, &channel, &sender_key, &sender_name, &content, reply_from);
            let conn = &mut gs.chat.connections[ci];
            conn.messages.push(crate::gui::ChatMessage {
                sender_name,
                sender_key,
                content,
                timestamp: crate::gui::pages::chat::format_timestamp(ts),
                timestamp_ms: ts,
                channel,
                server: url,
                ..Default::default()
            });
            while conn.messages.len() > 200 {
                conn.messages.remove(0);
            }
            if let Some(c) = notice {
                notices.push(c);
            }
        }
        Some("federated_chat") => {
            let server_id = val.get("server_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let server_name = val
                .get("server_name")
                .and_then(|v| v.as_str())
                .unwrap_or("federated")
                .to_string();
            let from_name = val.get("from_name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let content = val.get("content").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let ts = val.get("timestamp").and_then(|v| v.as_u64()).unwrap_or(0);
            let channel = val.get("channel").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if content.is_empty() || ts == 0 {
                return;
            }
            let room_open = crate::gui::pages::chat::commons_room_of(
                &gs.chat.chat_active_channel,
            ) == Some(channel.as_str());
            let conn = &mut gs.chat.connections[ci];
            // Same cross-carrier dedup key as the active arm.
            if conn.messages.iter().any(|m| {
                m.origin_server == server_id && m.timestamp_ms == ts && m.content == content
            }) {
                return;
            }
            if !room_open {
                if let Some(c) = conn.channels.iter_mut().find(|c| c.id == channel) {
                    c.unread = true;
                }
            }
            // A shared room's line to the notification rule (rung 2), live only, by the name I
            // signed in with here (engine/notify.rs `federated_line`).
            let url = conn.url.clone();
            let my_name = own_name::on_link(gs, ci);
            let now_ms = (crate::notifications::now_secs().max(0) as u64) * 1000;
            let notice = crate::engine::notify::federated_line(gs, &url, &my_name, &val, now_ms);
            let conn = &mut gs.chat.connections[ci];
            conn.messages.push(crate::gui::ChatMessage {
                sender_name: format!("{} ({})", from_name, server_name),
                sender_key: server_id.clone(),
                content,
                timestamp: crate::gui::pages::chat::format_timestamp(ts),
                timestamp_ms: ts,
                channel,
                server: conn.url.clone(),
                origin_server: server_id,
                ..Default::default()
            });
            while conn.messages.len() > 200 {
                conn.messages.remove(0);
            }
            if let Some(c) = notice {
                notices.push(c);
            }
        }
        // What was past its room's time is gone from that server: from its lines here too.
        Some("messages_expired") => {
            let conn = &mut gs.chat.connections[ci];
            crate::gui::pages::chat::keep_time::take_off(&mut conn.messages, &conn.channels, &conn.pins, &val);
        }
        // Sealed-sender DMs on a parked server: only its own fetch pages count, and a live DM moves
        // its read position only once that fetch is done (10o O1), and only to the very next
        // number; one past that fetches again (BUG-466).
        Some("dm_new") => {
            let notice = bg_dm_new(gs, ci, &val);
            notices.extend(notice.and_then(|c| crate::engine::member_rows::when_named(gs, c)));
        }
        Some("dm_batch") => bg_dm_batch(gs, ci, &val),
        // That relay skipped frames this link fell behind on (BUG-466): its mailbox is fetched again.
        Some("resync") => bg_resync(gs, ci),
        // A task given to me on this saved server, or one of mine changed (notifications rung 3).
        Some("task_notice") => {
            let url = gs.chat.connections[ci].url.clone();
            if let Some(c) = crate::engine::notify::task(gs, &url, &val) {
                notices.push(c);
            }
        }
        // Key cards asked of this link (2026-10-22): a card is good from any server, and each
        // is checked here before anything is sealed with it (engine/key_cards.rs).
        Some("key_cards") => crate::engine::key_cards::on_key_cards_frame(gs, &val),
        // BUG-135: an erase confirmed after the person switched away from that server.
        // The game left that server's world at the switch (`home_plot::follow_server`), so only the
        // link is closed and remembered, and the config saved so a restart does not dial it either.
        Some("account_erased") => {
            gs.account_erased_on_parked(ci, crate::gui::EraseOutcome::from_receipt(&val));
            gs.save_settings();
        }
        // Who can reach me there (step B, 2026-10-09): kept in that server's store, where its
        // "show as a request" rule and, once it is active again, the Safety page read it.
        Some("reach_settings") => {
            if let (Some(settings), Some(mut store)) = (crate::net::reach::ReachSettings::from_frame(&val), bg_dm_store(gs, ci)) {
                store.set_reach_settings(settings);
                store.save();
            }
        }
        // Whom I blocked, on any of my devices: the list is the identity's, not a server's.
        Some("block_list") => {
            let url = gs.chat.connections[ci].url.clone();
            crate::engine::block::on_held(gs, &url, &val);
        }
        // How long my lines may be there, and a Commons line of mine it refused (2026-10-24,
        // gui/pages/chat/line_limit.rs), kept under that server's address.
        Some("my_limits") => {
            let url = gs.chat.connections[ci].url.clone();
            crate::gui::pages::chat::line_limit::on_my_limits(gs, &url, &val);
        }
        Some("chat_refused") => {
            let url = gs.chat.connections[ci].url.clone();
            crate::gui::pages::chat::line_limit::on_refused(gs, &url, &val, Some(ci));
        }
        Some("name_taken") | Some("name_held") => {
            // Retrying with the same name would loop forever: a name that belongs to someone else
            // there is not offered again, and the link signs in without one; a name held, or a
            // refusal with no name offered (a ban), stops it, and says why.
            let again = val["type"] == "name_taken" && own_name::refused_on_link(gs, ci);
            let msg = val.get("message").and_then(|v| v.as_str()).unwrap_or(humanity_core::i18n::t("chat.status.name_taken"));
            let conn = &mut gs.chat.connections[ci];
            conn.ws = None;
            conn.identified = false;
            conn.manually_disconnected = !again;
            conn.status = humanity_core::i18n::tf("chat.status.sign_in_refused", &[("why", &msg)]);
            log::warn!("Background connect to {} refused: {}", conn.url, msg);
        }
        // Who this person is on that server, at sign-in and after a change (pages/own_name.rs).
        Some("my_name") => {
            let url = gs.chat.connections[ci].url.clone();
            own_name::on_my_name(gs, &url, &val);
        }
        Some("system") => {
            let msg = val.get("message").and_then(|v| v.as_str()).unwrap_or("");
            if msg.contains("Too many connection attempts") {
                let conn = &mut gs.chat.connections[ci];
                conn.rate_limited = true;
                conn.reconnect_delay = 65.0;
            }
        }
        // This person's own profile on this server, filed under its address so a switch to it has
        // it at once (gui/pages/own_profile.rs, BUG-196). Anyone else's is dropped. When this
        // server asks, the copy other servers keep goes back signed on this socket (BUG-191).
        Some("profile_data") => {
            let name = own_name::on_link(gs, ci);
            let url = gs.chat.connections[ci].url.clone();
            if let Some(signed) = crate::gui::pages::own_profile::take_own_copy(gs, &url, &val, &name) {
                if let Some(ws) = gs.chat.connections[ci].ws.as_ref() {
                    ws.send(&signed);
                }
            }
        }
        // Admin, tasks (but for their notices, above), listings, voice, game:
        // active-server concerns; their pages refetch after a switch. Dropped by design.
        _ => {}
    }
}

/// The people a sign-in is told of (`peer_list`): ourselves and the server's owner. Also notes each
/// one's key card time (engine/key_cards.rs), so a card newer than the one pinned is
/// fetched: a card is good from any server, so this link's word counts too.
pub(crate) fn parse_users(arr: Option<&serde_json::Value>, gs: &mut GuiState) -> Vec<crate::gui::ChatUser> {
    let mut users = Vec::new();
    for user in arr.and_then(|v| v.as_array()).into_iter().flatten() {
        let text = |k: &str| user.get(k).and_then(|v| v.as_str());
        let key = text("public_key").unwrap_or("").to_string();
        crate::engine::key_cards::note_listed(gs, &key, user.get("key_card_at").and_then(|v| v.as_u64()));
        users.push(crate::gui::ChatUser {
            name: text("display_name").unwrap_or("Anonymous").to_string(),
            public_key: key,
            role: text("role").unwrap_or("").to_string(),
            status: text("status").unwrap_or("online").to_string(),
        });
    }
    users
}

#[cfg(test)]
mod tests {
    /// BUG-135: a saved server whose account this identity erased is listed as a closed link
    /// that the background redial skips (it is marked manually disconnected), never dialed;
    /// every other saved server is dialed as before.
    ///
    /// Seen red 2026-10-04 on 825aa0af4 with the skip left out (every saved server dialed):
    /// "the erased server was dialed".
    #[test]
    fn a_saved_server_with_an_erased_account_is_listed_closed_not_dialed() {
        let mut gui = crate::gui::GuiState::default();
        gui.profile.profile_public_key = "ab12cd34".to_string();
        gui.identity.account_erased_on.insert(
            crate::gui::erased_entry("ab12cd34", "https://a.example"),
            crate::gui::EraseOutcome::Erased,
        );
        let closed = super::erased_link(&gui, "https://a.example/").expect("the erased server was dialed");
        assert!(closed.ws.is_none() && closed.manually_disconnected, "listed but open to the redial");
        assert_eq!(closed.url, "https://a.example");
        assert!(super::erased_link(&gui, "https://b.example").is_none(), "another saved server is not dialed");
    }

    /// BUG-135 on a parked link: the relay's erase receipt there closes the link, so the redial
    /// skips it, and remembers the server for this identity, so a restart lists it closed too. It
    /// raises no notice. On the page state alone since base service piece 1d (it read a dispatch
    /// line in engine/account_erase.rs's test before).
    ///
    /// Seen red 2026-12-15 with the `account_erased` arm deleted: "the link was left open".
    #[test]
    fn an_erase_receipt_on_a_parked_link_closes_it_and_remembers_it() {
        let mut gs = crate::gui::GuiState::default();
        gs.profile.profile_public_key = "ab12cd34".to_string();
        let (client, _sent) = crate::net::ws_client::WsClient::recording();
        gs.chat.connections.push(crate::gui::ServerConnection {
            url: "https://a.example".into(),
            display_url: "https://a.example".into(),
            ws: Some(client),
            identified: true,
            ..Default::default()
        });
        let mut notices = Vec::new();
        super::handle_bg_message(&mut gs, 0, r#"{"type":"account_erased"}"#, &mut notices);
        let link = &gs.chat.connections[0];
        assert!(link.ws.is_none() && link.manually_disconnected, "the link was left open");
        assert!(gs.account_erased_here("https://a.example"), "the server was not remembered");
        assert!(!super::redial_due(link), "the redial would dial it again");
        assert!(notices.is_empty());
    }

    #[test]
    fn merge_history_populates_the_carrier_buffer_from_the_real_api_shape() {
        let mut conn = crate::gui::ServerConnection {
            url: "https://a.example".into(),
            display_url: "https://a.example".into(),
            ..Default::default()
        };
        // The exact serialization /api/messages returns: RelayMessage rows,
        // chat + federated_chat mixed.
        let body = r#"{"messages":[
            {"type":"chat","from":"k1","from_name":"Alice","content":"hello","timestamp":1000,"channel":"global"},
            {"type":"chat","from":"k2","from_name":"Bela","content":"hey","timestamp":1500,"channel":"global"},
            {"type":"federated_chat","server_id":"deadbeef","server_name":"peer","from_name":"Cyra","content":"hi from afar","timestamp":2000,"channel":"global"}
        ],"cursor":3}"#;
        super::merge_history_into(&mut conn, body, "");
        assert_eq!(conn.messages.len(), 3, "all rows land in the carrier buffer");
        assert!(conn.messages.iter().all(|m| m.channel == "global"));
        assert_eq!(conn.messages[2].origin_server, "deadbeef");
        assert_eq!(conn.messages[2].sender_name, "Cyra (peer)");
        // Re-merging the same body is idempotent (dedup holds).
        super::merge_history_into(&mut conn, body, "");
        assert_eq!(conn.messages.len(), 3, "second merge must not duplicate");
    }
}
