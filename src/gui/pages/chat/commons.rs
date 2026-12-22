//! The Commons: rooms bridged across two or more of my servers, shown once (docs/design/
//! federation-ux.md, "The Commons"). Which of my servers make up a Commons room, how a line typed
//! there is routed, and the servers' federation links that decide it.
//!
//! Moved out of `gui/pages/chat.rs` on 2026-10-24 with the linked-servers rule (federation-ux.md,
//! build order 6). Before it, a room was matched across my servers BY NAME alone: the operator's
//! own "Super Secret Invite Only Server" (a node on his PC, `http://127.0.0.1:3210`) marks its
//! #global federated, so the app listed it as a third carrier of the public #global beside
//! united-humanity.us and public.guide, though it is linked to neither. Two separate rooms were
//! merged into one view, and a line typed there could be sent through the private server. Now a
//! Commons room is a group of LINKED servers, and every place that asks (the sidebar, the
//! per-server lists, the merged view, the header, the composer, read-only, send routing) takes its
//! servers from `commons_carriers`, so they cannot disagree. The sidebar section itself, which has
//! words, stays in chat.rs.

use crate::net::http::RequestExt;
use std::collections::HashMap;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use super::{norm_server_url, viewer_role};
use crate::gui::GuiState;

/// One Commons room: a federated channel that TWO OR MORE of my LINKED servers carry, so it
/// renders once in the COMMONS sidebar section instead of once per server. Rooms are still matched
/// by name, but only among servers that bridge with each other (`commons_carriers`).
pub(crate) struct CommonsRoom {
    /// Channel id/name (the wire channel string).
    pub name: String,
    /// How many of my servers bridge it, signed in now or not (the dots say which are).
    pub carriers: usize,
    /// Any carrier holds unread activity in this room.
    pub unread: bool,
    /// The signed-in carriers' urls, for the at-a-glance identity-color dots on the room row
    /// (field test 6: WHICH servers relay a room, without menus).
    pub carrier_urls: Vec<String>,
    /// Every carrier's url, signed in now or not: the servers whose own lists leave the room out,
    /// so a carrier whose socket dropped does not show it a second time.
    pub member_urls: Vec<String>,
}

/// The room name behind a Commons view id ("commons:global" -> "global"),
/// or None when the active channel is not a Commons view. A Commons room and
/// a same-named LOCAL channel are DIFFERENT rooms: the qualified id keeps
/// them apart (the operator's private #global must never blend into the
/// bridged #global, and vice versa).
pub(crate) fn commons_room_of(active_channel: &str) -> Option<&str> {
    active_channel.strip_prefix("commons:")
}

/// Open a Commons room: qualified view id, fresh buffer, history refetch,
/// and the unread mark cleared on every carrier.
pub(crate) fn open_commons_room(state: &mut GuiState, name: &str) {
    state.chat.chat_active_channel = format!("commons:{}", name);
    state.chat.chat_messages.clear();
    state.chat.history_fetched = false;
    if let Some(c) = state.chat.chat_channels.iter_mut().find(|c| c.id == name) {
        c.unread = false;
    }
    for conn in state.chat.connections.iter_mut() {
        if let Some(c) = conn.channels.iter_mut().find(|c| c.id == name) {
            c.unread = false;
        }
    }
}

/// Which of my servers make up one Commons room (`commons_carriers`).
#[derive(Debug, Default, PartialEq)]
pub(crate) struct CommonsCarriers {
    /// The active server is one of them.
    pub active: bool,
    /// The parked servers that are, as indexes into `state.connections`.
    pub parked: Vec<usize>,
    /// How many of them are signed in now (the active one connected, a parked one identified).
    pub signed_in: usize,
}

impl CommonsCarriers {
    /// Whether this is a Commons room at all: two or more of my servers bridge it, whether or not
    /// each is signed in at this moment (BUG-553: a carrier whose socket drops keeps the room, and
    /// a line typed there goes by another, `commons_route`).
    pub fn is_commons(&self) -> bool {
        self.active as usize + self.parked.len() >= 2
    }
}

/// Whether the active server's socket is up.
fn active_connected(state: &GuiState) -> bool {
    state.chat.ws_client.as_ref().map_or(false, |c| c.is_connected())
}

/// A server's identity for links: the web address its federation list names it by
/// (`wss://host/ws` and `https://host/` are both `https://host`), in lower case.
fn link_key(url: &str) -> String {
    crate::gui::widgets::image_cache::http_base(url).to_lowercase()
}

/// The servers that carry `room` as a bridged room and are linked to each other: my servers whose
/// channel list marks it federated, grouped by their federation links (either one's list naming
/// the other), the group holding the active server if it holds two or more, else the largest such
/// group. A server whose list has not arrived is linked to nobody. Servers in no group of two
/// keep the room in their own list (federation-ux.md, build order 6).
///
/// The group is made of the servers' LISTS, not of who is signed in at this moment (BUG-553,
/// 2026-12-19): before, a room two servers bridged stopped being a Commons room the moment either
/// socket dropped (or while a switched-to server signed in), so the open view had no route and
/// said "no connected server carries this room" though the other server carried it, and the room
/// jumped between the Commons and a server's own list. A list stays what its server last said
/// until the server sends another, so a dropped socket changes only `signed_in`: the dots, and
/// which carrier a line goes by.
pub(crate) fn commons_carriers(state: &GuiState, room: &str) -> CommonsCarriers {
    // (link key, signed in, None = the active server or Some(parked index)).
    let mut nodes: Vec<(String, bool, Option<usize>)> = Vec::new();
    if state.chat.chat_channels.iter().any(|c| c.id == room && c.federated) {
        nodes.push((link_key(&state.servers.server_url), active_connected(state), None));
    }
    for (i, c) in state.chat.connections.iter().enumerate() {
        if c.channels.iter().any(|ch| ch.id == room && ch.federated) {
            nodes.push((link_key(&c.url), c.identified, Some(i)));
        }
    }
    // Groups by links: a union-find over a handful of servers.
    let n = nodes.len();
    let mut up: Vec<usize> = (0..n).collect();
    fn root(up: &mut [usize], mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    for a in 0..n {
        for b in a + 1..n {
            if state.chat.federation_links.linked(&nodes[a].0, &nodes[b].0) {
                let (ra, rb) = (root(&mut up, a), root(&mut up, b));
                up[ra] = rb;
            }
        }
    }
    let roots: Vec<usize> = (0..n).map(|i| root(&mut up, i)).collect();
    let size = |r: usize| (0..n).filter(|&i| roots[i] == r).count();
    let active_group = (0..n).find(|&i| nodes[i].2.is_none()).map(|i| roots[i]).filter(|&r| size(r) >= 2);
    let chosen = active_group.or_else(|| {
        // The largest group of two or more; on a tie, the first listed.
        let mut best: Option<(usize, usize)> = None;
        for i in 0..n {
            let count = size(roots[i]);
            if count >= 2 && best.map_or(true, |(_, c)| count > c) {
                best = Some((roots[i], count));
            }
        }
        best.map(|(r, _)| r)
    });
    let Some(chosen) = chosen else { return CommonsCarriers::default() };
    let mut out = CommonsCarriers::default();
    for i in (0..n).filter(|&i| roots[i] == chosen) {
        match nodes[i].2 {
            None => out.active = true,
            Some(p) => out.parked.push(p),
        }
        if nodes[i].1 {
            out.signed_in += 1;
        }
    }
    out
}

/// What a Commons room is about: the description its carriers' lists hold for it (BUG-565,
/// 2026-12-19), the active server's first when it is a carrier, then the other carriers' in the
/// order they are listed; the first that says something (a blank one is none), or "" when none
/// does. Each server keeps its own description of a room it carries, so two may word it
/// differently: the one shown is the server the app is on, the one whose room a person would
/// edit. Only the room's carriers ([`commons_carriers`]) are asked, never a server of mine that
/// lists a room of the same name but bridges with neither.
pub(crate) fn commons_description(state: &GuiState, room: &str) -> String {
    let c = commons_carriers(state, room);
    let of = |list: &[crate::gui::ChatChannel]| list.iter().find(|ch| ch.id == room).map(|ch| ch.description.trim().to_string()).unwrap_or_default();
    let active = if c.active { Some(of(&state.chat.chat_channels)) } else { None };
    let parked = c.parked.iter().filter_map(|&i| state.chat.connections.get(i)).map(|conn| of(&conn.channels));
    active.into_iter().chain(parked).find(|d| !d.is_empty()).unwrap_or_default()
}

/// How far back a Commons room's merged view reaches (BUG-570, 2026-12-20): the time of the active
/// carrier's oldest line in the room while its server holds older posts the app has not read yet
/// (the room's read back, room_history.rs, says `older` above 0); None, every line of every carrier,
/// when it has none to read (its first post is shown), when its server never says what is older,
/// or when the active server is not a carrier. While the active carrier's first read of the room is
/// still to come, `u64::MAX`: no parked carrier's line at all ([`first_read_pending`], GitHub #84). A parked carrier's lines older than the horizon wait
/// until reading back reaches their time (rows.rs `in_conversation`).
///
/// WHY. A parked carrier keeps its newest lines of the room (engine/bg_connections.rs, fifty a read),
/// the active carrier its newest page and what was read back. Merged by time without a horizon, a
/// parked carrier's older lines stood at the top of the list above a gap of everything the active
/// carrier had not read: the operator's #announcements (2026-12-20) showed public.guide's fifty
/// Watchdog posts of 2026-11-04/05 at the top and united-humanity.us's changelog below, out of
/// sight when the list was drawn at its top ("it keeps clearing"), and reading back put each older
/// page below that block, not above. With the horizon every line shown stands in time order with
/// nothing missing between, and a page read back goes in above the top, the reader's place kept.
pub(crate) fn commons_horizon(state: &GuiState, room: &str, linked: &CommonsCarriers) -> Option<u64> {
    if !linked.active {
        return None;
    }
    if first_read_pending(state, room) {
        return Some(u64::MAX);
    }
    let r = state.chat.read_back.as_ref()?;
    if r.channel != room || r.server != super::norm_server_url(&state.servers.server_url) || !r.older.is_some_and(|o| o > 0) {
        return None;
    }
    state.chat.chat_messages.iter().filter(|m| m.channel == room).map(|m| m.timestamp_ms).min()
}

/// Is the active server's first read of the open Commons `room` still to come: connected, its read
/// of the room not yet asked or on its way, and no answer taken yet (no read back of the room on
/// this server, which the first answer makes: room_history.rs `note_newest`)? (GitHub #84,
/// 2026-12-21.) Until then the view shows no parked carrier's line and says it is loading
/// (rows.rs `draw`).
///
/// WHY. A parked carrier keeps its newest lines of the room (engine/bg_connections.rs), which may be
/// old ones, and with no read back yet there was no horizon, so for the second the active read took
/// (three requests in a row) the view was the parked carrier's kept lines alone; then the read came
/// and the list was swapped for the newest page. The operator, opening Commons #global
/// (2026-12-21): "it starts with old messages seen here, then after a second or so it switches to
/// the current but, flickers a bunch as it is doing so." A read that failed (asked, no answer
/// taken) or an active server that is not connected is not waited for: the parked carriers' lines
/// show, so a room never stands empty because one of its servers did not answer.
pub(crate) fn first_read_pending(state: &GuiState, room: &str) -> bool {
    let server = super::norm_server_url(&state.servers.server_url);
    active_connected(state)
        && super::room_history::history_channel(state).as_deref() == Some(room)
        && (!state.chat.history_fetched || state.chat.history_rx.is_some())
        && state.chat.room_failed.is_none() // read again after a failure: what shows stays
        && !state.chat.read_back.as_ref().is_some_and(|r| r.channel == room && r.server == server)
}

/// Is `room` on `server` (normalised, `norm_server_url`) one Commons room with another of my
/// servers: grouped by [`commons_carriers`], this server among its carriers? Then every carrier
/// delivers its own copy of a line said there, and a notice about it is one notice, whichever
/// carrier brought it (the burst guard and the in-app list key it `commons:<room>`,
/// `notifications::decide::burst_key`; notifications rung 2 part 2).
pub(crate) fn in_commons(state: &GuiState, server: &str, room: &str) -> bool {
    let c = commons_carriers(state, room);
    if !c.is_commons() {
        return false;
    }
    let norm = super::norm_server_url;
    (c.active && norm(&state.servers.server_url) == server) || c.parked.iter().any(|&i| state.chat.connections.get(i).is_some_and(|k| norm(&k.url) == server))
}

/// How a line typed in a Commons room is sent: through the active server when it is one of the
/// room's carriers and connected, else through the first parked carrier with a live socket. The
/// send (chat.rs `send_composed_content`), the message box's limit (line_limit.rs), the composer
/// hint and read-only all ask this, so the server shown is the one the line goes to. (false,
/// None): no carrier is connected. A carrier whose socket dropped is still one of the room's
/// (BUG-553), so with two carriers the line goes by the other: the failover the Commons promises
/// (federation-ux.md, "Send routing = resilience made visible").
pub(crate) fn commons_route(state: &GuiState, room: &str) -> (bool, Option<usize>) {
    let c = commons_carriers(state, room);
    if c.active && active_connected(state) {
        return (true, None);
    }
    let parked = c.parked.into_iter().find(|&i| {
        let conn = &state.chat.connections[i];
        conn.identified && conn.ws.is_some()
    });
    (false, parked)
}

/// Whether the resolved Commons send carrier treats `room` as read-only for
/// THIS user (admins/mods still post -- e.g. #announcements). None = no
/// connected carrier at all. Field test 5: bridged read-only rooms must not
/// accept posts through the side door of a different carrier.
pub(crate) fn commons_room_read_only(state: &GuiState, room: &str) -> Option<bool> {
    let is_mod = |role: &str| crate::net::roles::is_staff_role(role);
    match commons_route(state, room) {
        (true, _) => {
            let ro = state.chat.chat_channels.iter().find(|c| c.id == room).map(|c| c.post_level.staff_only()).unwrap_or(false);
            Some(ro && !is_mod(&viewer_role(state)))
        }
        (false, Some(i)) => {
            let conn = &state.chat.connections[i];
            let ro = conn.channels.iter().find(|ch| ch.id == room).map(|ch| ch.post_level.staff_only()).unwrap_or(false);
            let role = conn
                .users
                .iter()
                .find(|u| u.public_key == state.profile.profile_public_key)
                .map(|u| u.role.clone())
                .unwrap_or_default();
            Some(ro && !is_mod(&role))
        }
        (false, None) => None,
    }
}

/// The Commons rooms: every room some server of mine marks federated whose linked carriers
/// (`commons_carriers`) number two or more, signed in now or not.
pub(crate) fn commons_rooms(state: &GuiState) -> Vec<CommonsRoom> {
    let mut names: Vec<String> = state.chat.chat_channels.iter().filter(|c| c.federated).map(|c| c.id.clone()).collect();
    for conn in &state.chat.connections {
        names.extend(conn.channels.iter().filter(|c| c.federated).map(|c| c.id.clone()));
    }
    names.sort();
    names.dedup();
    let connected = active_connected(state);
    names
        .into_iter()
        .filter_map(|name| {
            let c = commons_carriers(state, &name);
            if !c.is_commons() {
                return None;
            }
            let unread_in = |chs: &Vec<crate::gui::ChatChannel>| chs.iter().any(|ch| ch.id == name && ch.unread);
            let mut unread = false;
            let mut carrier_urls = Vec::new();
            let mut member_urls = Vec::new();
            if c.active {
                unread |= unread_in(&state.chat.chat_channels);
                let url = norm_server_url(&state.servers.server_url);
                if connected {
                    carrier_urls.push(url.clone());
                }
                member_urls.push(url);
            }
            for &i in &c.parked {
                let conn = &state.chat.connections[i];
                unread |= unread_in(&conn.channels);
                if conn.identified {
                    carrier_urls.push(conn.url.clone());
                }
                member_urls.push(conn.url.clone());
            }
            Some(CommonsRoom { carriers: member_urls.len(), unread, carrier_urls, member_urls, name })
        })
        .collect()
}

/// The Commons rooms `server_url` is a carrier of: the rooms that list moves to the COMMONS
/// section. A room another group of my servers bridges, but this server is not linked to, stays in
/// this server's own list. A carrier signed out at the moment counts too (`member_urls`), so the
/// room is never shown both in the Commons and in that server's list.
pub(crate) fn commons_rooms_carried_by(state: &GuiState, server_url: &str) -> std::collections::HashSet<String> {
    let me = norm_server_url(server_url);
    commons_rooms(state).into_iter().filter(|r| r.member_urls.iter().any(|u| *u == me)).map(|r| r.name).collect()
}

/// Once a frame, on the page state (engine/bg_connections.rs): a Commons view whose room is bridged
/// no more, because a server deleted the room, stopped federating it or stopped linking with the
/// others, is left (BUG-553). It goes to the same room on the active server when that server
/// lists it, else to the active server's #global, else to its first room. Before, the view stayed
/// open with no carrier: an empty room whose message box said "no connected server carries this
/// room" (the operator's #fire-disciples, 2026-12-19, deleted on one server and then the other),
/// while the room, where it still existed, sat in that server's own list. Nothing is said: the
/// room is where the list shows it, as a deleted room's reader lands in #global
/// (`land_if_room_gone`).
pub(crate) fn leave_if_unbridged(state: &mut GuiState) {
    let Some(room) = commons_room_of(&state.chat.chat_active_channel) else { return };
    if commons_carriers(state, room).is_commons() {
        return;
    }
    let room = room.to_string();
    let main = humanity_protocol::chat_access::MAIN_CHANNEL;
    let listed = |id: &str| state.chat.chat_channels.iter().any(|c| c.id == id);
    let to = if listed(&room) {
        room
    } else if listed(main) || state.chat.chat_channels.is_empty() {
        main.to_string()
    } else {
        state.chat.chat_channels[0].id.clone()
    };
    log::info!("The Commons room #{} is bridged by fewer than two of my servers now: opening #{to}", &state.chat.chat_active_channel["commons:".len()..]);
    state.chat.chat_active_channel = to;
    state.chat.chat_reply_to = None;
    state.chat.chat_messages.clear();
    state.chat.history_fetched = false;
}

/// When a server's federation list is asked for again: links change by an operator's decision,
/// so rarely; a failed answer is tried again sooner.
const LINKS_REFRESH: Duration = Duration::from_secs(600);
const LINKS_RETRY: Duration = Duration::from_secs(30);

/// Each of my servers' federation links, from its own GET /api/federation/servers, asked when the
/// app is signed in to it and again every ten minutes (`pump_federation_links`). Not a cache of
/// anything the app could compute: it is what each server says it bridges with.
#[derive(Default)]
pub struct FederationLinks {
    /// Server (`link_key`) -> the servers its list names (`link_key`).
    known: HashMap<String, Vec<String>>,
    /// When each server's list is asked for next.
    due: HashMap<String, Instant>,
    /// Lists being fetched: (server, the answer).
    in_flight: Vec<(String, Receiver<Result<Vec<String>, String>>)>,
}

impl FederationLinks {
    /// Whether two of my servers bridge with each other: either one's list names the other.
    pub fn linked(&self, a: &str, b: &str) -> bool {
        let names = |x: &str, y: &str| self.known.get(x).map_or(false, |l| l.iter().any(|p| p == y));
        a == b || names(a, b) || names(b, a)
    }

    /// Tests elsewhere: `a`'s list names `b`, by their addresses.
    #[cfg(test)]
    pub(crate) fn link_for_tests(&mut self, a: &str, b: &str) {
        self.known.entry(link_key(a)).or_default().push(link_key(b));
    }
}

/// The servers a GET /api/federation/servers answer names (each entry's `url`), as `link_key`s.
fn parse_links(body: &str) -> Result<Vec<String>, String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let list = v.as_array().ok_or("not a list")?;
    Ok(list.iter().filter_map(|e| e.get("url").and_then(|u| u.as_str())).filter(|u| !u.is_empty()).map(link_key).collect())
}

/// Once a frame: take in the federation lists that arrived, and ask each server I am signed in
/// to for its list when it is due, on a worker thread (never the render thread). Called from the
/// background-connection pump (engine/bg_connections.rs).
pub(crate) fn pump_federation_links(state: &mut GuiState) {
    let now = Instant::now();
    let links = &mut state.chat.federation_links;
    let mut i = 0;
    while i < links.in_flight.len() {
        let answer = match links.in_flight[i].1.try_recv() {
            Ok(a) => a,
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                i += 1;
                continue;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Err("the fetch ended without an answer".to_string()),
        };
        let (server, _) = links.in_flight.remove(i);
        match answer {
            Ok(peers) => {
                links.known.insert(server.clone(), peers);
                links.due.insert(server, now + LINKS_REFRESH);
            }
            Err(e) => {
                // Kept as it was (nothing, the first time): a slow or failed answer never links.
                log::warn!("federation list of {server} not read: {e}");
                links.due.insert(server, now + LINKS_RETRY);
            }
        }
    }
    let mut signed_in: Vec<String> = Vec::new();
    if active_connected(state) {
        signed_in.push(state.servers.server_url.clone());
    }
    signed_in.extend(state.chat.connections.iter().filter(|c| c.identified && c.ws.is_some()).map(|c| c.display_url.clone()));
    let links = &mut state.chat.federation_links;
    for url in signed_in {
        let key = link_key(&url);
        if key.is_empty() || links.in_flight.iter().any(|(s, _)| *s == key) || links.due.get(&key).map_or(false, |d| now < *d) {
            continue;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let api = format!("{key}/api/federation/servers");
        std::thread::spawn(move || {
            let answer = crate::net::http::get(&api)
                .within(Duration::from_secs(8))
                .call()
                .map_err(|e| e.to_string())
                .and_then(|r| r.into_body().read_to_string().map_err(|e| e.to_string()))
                .and_then(|body| parse_links(&body));
            let _ = tx.send(answer);
        });
        links.in_flight.push((key, rx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::{ChatChannel, ServerConnection};

    fn conn(url: &str, identified: bool, channels: &[(&str, bool, bool)]) -> ServerConnection {
        ServerConnection {
            url: url.to_string(),
            identified,
            channels: channels
                .iter()
                .map(|(id, federated, unread)| ChatChannel {
                    id: id.to_string(),
                    name: id.to_string(),
                    federated: *federated,
                    unread: *unread,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }

    /// `a`'s federation list names `b` (as the two public servers' lists name each other).
    fn link(state: &mut GuiState, a: &str, b: &str) {
        state.chat.federation_links.known.entry(link_key(a)).or_default().push(link_key(b));
    }

    #[test]
    fn a_room_two_linked_servers_bridge_is_commons_and_one_server_is_not() {
        let mut state = GuiState::default();
        // Active connection is offline (no ws), so carriers come from the
        // two background connections.
        state.chat.connections.push(conn("https://a", true, &[("global", true, false), ("ops", true, false)]));
        state.chat.connections.push(conn("https://b", true, &[("global", true, true), ("lounge", false, false)]));
        link(&mut state, "https://a", "https://b");
        let rooms = commons_rooms(&state);
        assert_eq!(rooms.len(), 1, "only the room BOTH servers federate qualifies");
        assert_eq!(rooms[0].name, "global");
        assert_eq!(rooms[0].carriers, 2);
        assert_eq!(commons_route(&state, "global").0, false, "active connection is offline, so a send goes by a background carrier");
        assert!(rooms[0].unread, "unread on ANY carrier lights the room");
    }

    #[test]
    fn same_name_without_the_federated_flag_never_merges() {
        let mut state = GuiState::default();
        state.chat.connections.push(conn("https://a", true, &[("global", false, false)]));
        state.chat.connections.push(conn("https://b", true, &[("global", false, false)]));
        link(&mut state, "https://a", "https://b");
        assert!(commons_rooms(&state).is_empty(), "two plain #global rooms stay separate");
    }

    /// The operator's case (2026-10-24): two linked public servers and a private node on this PC,
    /// all three marking #global federated. The private node is not linked to either, so it is no
    /// carrier, keeps its #global in its own list, and is never routed through. Seen red before
    /// the rule: the private node was the room's third carrier.
    #[test]
    fn a_server_linked_to_neither_is_no_carrier_of_their_room() {
        let mut state = GuiState::default();
        state.chat.connections.push(conn("https://united-humanity.us", true, &[("global", true, false)]));
        state.chat.connections.push(conn("http://127.0.0.1:3210", true, &[("global", true, false)]));
        state.chat.connections.push(conn("https://public.guide", true, &[("global", true, false)]));
        link(&mut state, "https://united-humanity.us", "https://public.guide");
        link(&mut state, "https://public.guide", "https://united-humanity.us");
        let c = commons_carriers(&state, "global");
        assert_eq!(c.parked, vec![0, 2], "the two linked servers, not the private node");
        assert!(c.is_commons());
        let rooms = commons_rooms(&state);
        assert_eq!(rooms.len(), 1);
        assert_eq!(rooms[0].carrier_urls, vec!["https://united-humanity.us".to_string(), "https://public.guide".to_string()]);
        assert!(commons_rooms_carried_by(&state, "https://public.guide").contains("global"));
        assert!(!commons_rooms_carried_by(&state, "http://127.0.0.1:3210").contains("global"), "it stays in the private node's own list");
    }

    /// `in_commons` (notifications, the critic's review of part 2): the room on a server that is one
    /// of its linked carriers is one Commons room; the same name on a server linked to neither, a
    /// room not marked federated, and a room only one server carries are each that server's own.
    /// Seen red 2026-10-31 with `in_commons` answering false throughout ("the first carrier").
    #[test]
    fn in_commons_is_a_carriers_room_and_nothing_else() {
        let mut state = GuiState::default();
        state.chat.connections.push(conn("https://united-humanity.us", true, &[("global", true, false), ("ops", false, false)]));
        state.chat.connections.push(conn("http://127.0.0.1:3210", true, &[("global", true, false)]));
        state.chat.connections.push(conn("https://public.guide", true, &[("global", true, false), ("solo", true, false)]));
        link(&mut state, "https://united-humanity.us", "https://public.guide");
        assert!(in_commons(&state, "https://united-humanity.us", "global"), "the first carrier");
        assert!(in_commons(&state, "https://public.guide", "global"), "the second carrier");
        assert!(!in_commons(&state, "http://127.0.0.1:3210", "global"), "a server linked to neither");
        assert!(!in_commons(&state, "https://united-humanity.us", "ops"), "not federated");
        assert!(!in_commons(&state, "https://public.guide", "solo"), "one carrier is no Commons room");
    }

    #[test]
    fn a_server_whose_list_has_not_arrived_is_linked_to_nobody() {
        let mut state = GuiState::default();
        state.chat.connections.push(conn("https://a", true, &[("global", true, false)]));
        state.chat.connections.push(conn("https://b", true, &[("global", true, false)]));
        assert!(commons_rooms(&state).is_empty(), "no lists yet, no Commons: safe by default");
        link(&mut state, "https://b", "https://a");
        assert_eq!(commons_rooms(&state).len(), 1, "one list naming the other is enough");
    }

    #[test]
    fn a_link_is_the_same_server_however_its_address_is_written() {
        let mut state = GuiState::default();
        state.chat.connections.push(conn("wss://a.example/ws", true, &[("global", true, false)]));
        state.chat.connections.push(conn("https://B.example/", true, &[("global", true, false)]));
        link(&mut state, "https://a.example", "https://b.example");
        assert_eq!(commons_carriers(&state, "global").parked, vec![0, 1]);
        assert_eq!(parse_links(r#"[{"server_id":"x","url":"https://Public.Guide/","status":"offline"},{"url":""}]"#), Ok(vec!["https://public.guide".to_string()]));
    }

    #[test]
    fn opening_a_commons_room_uses_the_qualified_id_and_clears_carrier_unread() {
        let mut state = GuiState::default();
        state.chat.connections.push(conn("https://a", true, &[("global", true, true)]));
        state.chat.connections.push(conn("https://b", true, &[("global", true, true)]));
        open_commons_room(&mut state, "global");
        // The qualified id keeps the bridged room distinct from any
        // same-named LOCAL channel (the private #global must never blend
        // into the Commons view).
        assert_eq!(state.chat.chat_active_channel, "commons:global");
        assert_eq!(commons_room_of(&state.chat.chat_active_channel), Some("global"));
        assert!(
            state.chat.connections.iter().all(|c| c.channels.iter().all(|ch| !ch.unread)),
            "opening the room clears unread on every carrier"
        );
    }

    /// A server that has not signed in yet this run has no channel list (the relay sends it only
    /// on a signed-in socket), so it bridges nothing yet. (Before BUG-553 this test gave the
    /// half-connected server a list and asked that it not count: a list-holding server that is not
    /// signed in is now one whose socket dropped, and it does count, below.)
    #[test]
    fn a_server_that_has_not_signed_in_yet_has_no_list_and_carries_nothing() {
        let mut state = GuiState::default();
        state.chat.connections.push(conn("https://a", true, &[("global", true, false)]));
        state.chat.connections.push(conn("https://b", false, &[]));
        link(&mut state, "https://a", "https://b");
        assert!(commons_rooms(&state).is_empty(), "a server with no list yet is not a carrier");
    }

    /// The operator's two servers, as his app holds them (2026-12-19): united-humanity.us active,
    /// public.guide parked, linked both ways, both bridging #global and #fire-disciples, both
    /// signed in.
    fn operators_two_servers() -> GuiState {
        let mut state = GuiState::default();
        state.servers.server_url = "https://united-humanity.us".to_string();
        state.chat.ws_client = Some(crate::net::ws_client::WsClient::recording().0);
        state.chat.chat_channels = [("global", true), ("fire-disciples", true), ("local", false)]
            .iter()
            .map(|(id, federated)| ChatChannel { id: id.to_string(), name: id.to_string(), federated: *federated, ..Default::default() })
            .collect();
        let mut pg = conn("https://public.guide", true, &[("global", true, false), ("fire-disciples", true, false)]);
        pg.ws = Some(crate::net::ws_client::WsClient::recording().0);
        state.chat.connections.push(pg);
        link(&mut state, "https://united-humanity.us", "https://public.guide");
        link(&mut state, "https://public.guide", "https://united-humanity.us");
        state
    }

    /// BUG-553: a Commons room outlives one carrier's socket. Before, a room two servers bridged
    /// stopped being a Commons room when either socket dropped: it left the Commons for the other
    /// server's own list, and its open view had no route, so the message box said "no connected
    /// server carries this room" while the other server carried it. Now the room is the servers'
    /// lists: it stays, its dots show only the carrier signed in, a line goes by that carrier,
    /// and the dropped server's own list still leaves it out. Seen red 2026-12-19 with the group
    /// counted by who is signed in, as before: "still a Commons room with one socket down"
    /// (`commons_rooms` empty).
    #[test]
    fn a_carrier_whose_socket_drops_keeps_the_room_and_a_line_goes_by_the_other() {
        let mut state = operators_two_servers();
        let uh = norm_server_url("https://united-humanity.us");
        assert_eq!(commons_rooms(&state).iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), vec!["fire-disciples", "global"]);

        // public.guide's socket drops (bg_connections.rs `link_frame`).
        state.chat.connections[0].ws = None;
        state.chat.connections[0].identified = false;
        let rooms = commons_rooms(&state);
        let room = rooms.iter().find(|r| r.name == "fire-disciples").expect("still a Commons room with one socket down");
        assert_eq!(room.carriers, 2, "both servers still bridge it");
        assert_eq!(room.carrier_urls, vec![uh.clone()], "the dots show only the carrier signed in");
        assert!(commons_rooms_carried_by(&state, "https://public.guide").contains("fire-disciples"), "and public.guide's own list does not show it a second time");
        assert_eq!(commons_route(&state, "fire-disciples"), (true, None), "a line goes by united-humanity.us");

        // The other way round: the active server's socket is down, public.guide's is up.
        state.chat.connections[0].ws = Some(crate::net::ws_client::WsClient::recording().0);
        state.chat.connections[0].identified = true;
        state.chat.ws_client = None;
        assert_eq!(commons_route(&state, "fire-disciples"), (false, Some(0)), "a line goes by public.guide");

        // Both down: the room is still theirs, and no line can go (the message box says so).
        state.chat.connections[0].ws = None;
        state.chat.connections[0].identified = false;
        assert!(commons_carriers(&state, "fire-disciples").is_commons());
        assert_eq!(commons_route(&state, "fire-disciples"), (false, None));
    }

    /// BUG-553: the operator's #fire-disciples, deleted on united-humanity.us and then on
    /// public.guide (his game.log, 2026-12-19). The open Commons view of a room bridged no more is
    /// left: for the same room on the active server when it still lists it, else for #global; a
    /// room still bridged, or with only a socket down, keeps its view. Before, the view stayed
    /// open, empty, with "no connected server carries this room" in its message box. Seen red
    /// 2026-12-19 with `leave_if_unbridged` returning at once: "deleted on the active server, the
    /// view lands in #global" (left: "commons:fire-disciples", right: "global").
    #[test]
    fn a_commons_view_whose_room_is_bridged_no_more_is_left_for_where_the_room_still_is() {
        let mut state = operators_two_servers();
        let open = |state: &mut GuiState| {
            open_commons_room(state, "fire-disciples");
            state.chat.chat_messages.push(crate::gui::ChatMessage { content: "kept?".into(), channel: "fire-disciples".into(), ..Default::default() });
            state.chat.history_fetched = true;
        };
        open(&mut state);
        leave_if_unbridged(&mut state);
        assert_eq!(state.chat.chat_active_channel, "commons:fire-disciples", "a room still bridged keeps its view");
        state.chat.connections[0].ws = None;
        state.chat.connections[0].identified = false;
        leave_if_unbridged(&mut state);
        assert_eq!(state.chat.chat_active_channel, "commons:fire-disciples", "so does one with a socket down");

        // Deleted on the active server: the room lives on public.guide alone, in its own list.
        state.chat.chat_channels.retain(|c| c.id != "fire-disciples");
        leave_if_unbridged(&mut state);
        assert_eq!(state.chat.chat_active_channel, "global", "deleted on the active server, the view lands in #global");
        assert!(state.chat.chat_messages.is_empty() && !state.chat.history_fetched, "with its own history to read");
        assert!(!commons_rooms_carried_by(&state, "https://public.guide").contains("fire-disciples"), "public.guide's own list shows the room");

        // Deleted on public.guide instead: the same room on the active server.
        state.chat.chat_channels.push(ChatChannel { id: "fire-disciples".into(), name: "fire-disciples".into(), federated: true, ..Default::default() });
        open(&mut state);
        state.chat.connections[0].channels.retain(|c| c.id != "fire-disciples");
        leave_if_unbridged(&mut state);
        assert_eq!(state.chat.chat_active_channel, "fire-disciples", "the room as the active server has it");

        // A view that is not a Commons view is never touched here.
        state.chat.chat_active_channel = "lost".into();
        leave_if_unbridged(&mut state);
        assert_eq!(state.chat.chat_active_channel, "lost", "a plain room is land_if_room_gone's");
    }
}

// The Commons view drawn as the operator's desktop has it (BUG-570).
#[cfg(test)]
#[path = "commons_view_tests.rs"]
mod commons_view_tests;
