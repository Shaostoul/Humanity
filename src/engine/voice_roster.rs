//! The voice room follows the server's list of who is in it (2026-12-22).
//!
//! The server decides who may be in a channel's voice room (relay/handlers/voice_access.rs) and takes
//! off its list whoever left, whose connection dropped, or who may no longer be there. The voice
//! itself goes between the devices, so each app has to hang up on them. Someone whose connection
//! dropped signs in again within seconds and is put back, so they are given [`GONE_FOR`] first (the
//! website's: web/chat/chat-voice-rooms.js `ROOM_GONE_MS`).

use std::collections::HashSet;
use std::time::{Duration, Instant};

use crate::gui::GuiState;

/// How long someone may be off the room's list before this app hangs up on them.
pub(crate) const GONE_FOR: Duration = Duration::from_secs(15);

/// A `voice_channel_list` frame, after the rosters it names were taken (frame_ws_poll.rs). It names
/// every room we may join, so a channel it leaves out has nobody we may see in voice, and being in the
/// room of one means we may no longer be: we leave. Then whoever we are connected to and is off our
/// room's list starts their wait.
pub(crate) fn on_list(gs: &mut GuiState, frame: &serde_json::Value, now: Instant) {
    let Some(channels) = frame.get("channels").and_then(|c| c.as_array()) else { return };
    let listed: HashSet<&str> = channels.iter().filter_map(|c| c.get("id").and_then(|i| i.as_str())).collect();
    for c in gs.chat.chat_channels.iter_mut().filter(|c| !listed.contains(c.id.as_str())) {
        c.voice_participants.clear();
    }
    let Some(room) = gs.calls.voice_active_room.clone() else {
        gs.calls.voice_off_list.clear();
        return;
    };
    // The room is on this server's list of channels, joined: a server switch parks that list
    // (frame_ws_poll.rs `voice_rejoin_frame`), and another server's list says nothing about it.
    let Some(channel) = gs.chat.chat_channels.iter().find(|c| c.id == room && c.voice_joined) else { return };
    if !listed.contains(room.as_str()) {
        crate::gui::pages::chat::set_voice_room(gs, &room, false);
        gs.calls.voice_off_list.clear();
        return;
    }
    let here: HashSet<String> = channel.voice_participants.iter().map(|(k, _)| k.clone()).collect();
    gs.calls.voice_off_list.retain(|k, _| !here.contains(k));
    let connected: Vec<String> = gs.calls.voice_connected_peers.iter().filter(|k| !here.contains(*k)).cloned().collect();
    for key in connected {
        start_the_wait(gs, key, now);
    }
    // The room is mine to be in and the list has me out of it: say the join again (the server refuses
    // it, and nothing more happens, when I may not be there after all).
    if !here.contains(&gs.profile.profile_public_key) {
        if let Some(client) = &gs.chat.ws_client {
            client.send(&serde_json::json!({ "type": "voice_room", "action": "join", "room_id": room }).to_string());
        }
    }
}

/// The voice connection to `peer` came up (frame_net.rs). Someone taken off the list while it was being
/// made gets the same wait, since no other list need come.
pub(crate) fn on_connected(gs: &mut GuiState, peer: &str, now: Instant) {
    gs.calls.voice_connected_peers.insert(peer.to_string());
    let Some(room) = gs.calls.voice_active_room.as_deref() else { return };
    let Some(channel) = gs.chat.chat_channels.iter().find(|c| c.id == room && c.voice_joined) else { return };
    if !channel.voice_participants.iter().any(|(k, _)| k == peer) {
        start_the_wait(gs, peer.to_string(), now);
    }
}

/// Start `key`'s wait, unless it runs already or they are the person I am in a call with.
fn start_the_wait(gs: &mut GuiState, key: String, now: Instant) {
    if gs.calls.call_active.as_ref().is_none_or(|(k, _)| *k != key) {
        gs.calls.voice_off_list.entry(key).or_insert(now);
    }
}

/// Hang up on whoever has been off the room's list for [`GONE_FOR`]. Run with the calls' other waits
/// (engine/call_relay.rs `pump`), on every frame and every network tick.
pub(crate) fn hang_up_on_the_gone(gs: &mut GuiState, now: Instant) {
    let gone: Vec<String> = gs
        .calls
        .voice_off_list
        .iter()
        .filter(|(_, since)| now.saturating_duration_since(**since) >= GONE_FOR)
        .map(|(k, _)| k.clone())
        .collect();
    for key in gone {
        gs.calls.voice_off_list.remove(&key);
        gs.calls.voice_connected_peers.remove(&key);
        if let Some(webrtc) = &gs.calls.webrtc {
            webrtc.close_peer(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::ChatChannel;

    /// In voice in "crew", connected to `peers`, all of them on its list.
    fn in_crew(peers: &[&str]) -> GuiState {
        let mut gs = GuiState::default();
        for id in ["lounge", "crew"] {
            gs.chat.chat_channels.push(ChatChannel { id: id.into(), voice_enabled: true, ..Default::default() });
        }
        gs.chat.chat_channels[1].voice_joined = true;
        gs.calls.voice_active_room = Some("crew".into());
        gs.calls.voice_connected_peers = peers.iter().map(|p| p.to_string()).collect();
        gs
    }

    /// The server's list, `rooms` as (id, who is in it), taken as frame_ws_poll.rs takes it.
    fn list(gs: &mut GuiState, rooms: &[(&str, &[&str])], now: Instant) {
        let channels: Vec<serde_json::Value> = rooms
            .iter()
            .map(|(id, keys)| serde_json::json!({ "id": id, "name": id, "participants": keys.iter().map(|k| serde_json::json!({ "public_key": k, "display_name": k })).collect::<Vec<_>>() }))
            .collect();
        for (id, keys) in rooms {
            if let Some(c) = gs.chat.chat_channels.iter_mut().find(|c| c.id == *id) {
                c.voice_participants = keys.iter().map(|k| (k.to_string(), k.to_string())).collect();
            }
        }
        on_list(gs, &serde_json::json!({ "type": "voice_channel_list", "channels": channels }), now);
    }

    fn connected(gs: &GuiState) -> Vec<&str> {
        let mut v: Vec<&str> = gs.calls.voice_connected_peers.iter().map(String::as_str).collect();
        v.sort_unstable();
        v
    }

    /// Seen red 2026-12-22: with nobody hung up on, left ["ann", "bo"], right ["ann"].
    #[test]
    fn whoever_is_taken_off_the_list_is_hung_up_on() {
        let start = Instant::now();
        let mut gs = in_crew(&["ann", "bo"]);
        list(&mut gs, &[("lounge", &[]), ("crew", &["me", "ann"])], start);
        hang_up_on_the_gone(&mut gs, start + GONE_FOR - Duration::from_secs(1));
        assert_eq!(connected(&gs), ["ann", "bo"], "a dropped connection is given its time to come back");
        hang_up_on_the_gone(&mut gs, start + GONE_FOR);
        assert_eq!(connected(&gs), ["ann"], "Bo, off the list all that time, is hung up on");
    }

    /// Seen red 2026-12-22: with the wait not stopped by their return, left [], right ["bo"].
    #[test]
    fn someone_back_on_the_list_in_time_keeps_their_connection() {
        let start = Instant::now();
        let mut gs = in_crew(&["bo"]);
        list(&mut gs, &[("crew", &["me"])], start);
        list(&mut gs, &[("crew", &["me", "bo"])], start + Duration::from_secs(5));
        hang_up_on_the_gone(&mut gs, start + GONE_FOR * 4);
        assert_eq!(connected(&gs), ["bo"]);
    }

    /// Seen red 2026-12-22: without leaving, "a room that is not on my list is left", left Some("crew").
    #[test]
    fn a_room_that_is_not_on_my_list_is_left() {
        let mut gs = in_crew(&["ann"]);
        gs.chat.chat_channels[1].voice_participants = vec![("ann".into(), "Ann".into())];
        list(&mut gs, &[("lounge", &[])], Instant::now());
        assert_eq!(gs.calls.voice_active_room, None, "a room that is not on my list is left");
        assert!(!gs.chat.chat_channels[1].voice_joined, "and not marked joined");
        assert!(gs.chat.chat_channels[1].voice_participants.is_empty(), "nor is anyone shown in it");
    }

    #[test]
    fn another_server_s_list_leaves_the_room_alone() {
        let mut gs = in_crew(&["ann"]);
        gs.chat.chat_channels.clear(); // switched server: that list is parked
        list(&mut gs, &[("lounge", &[])], Instant::now());
        assert_eq!(gs.calls.voice_active_room.as_deref(), Some("crew"));
    }

    /// Seen red 2026-12-22: with `on_connected` starting no wait, left ["ann", "bo"], right ["ann"].
    #[test]
    fn someone_taken_off_while_connecting_is_hung_up_on_too() {
        let start = Instant::now();
        let mut gs = in_crew(&[]);
        list(&mut gs, &[("crew", &["me", "ann"])], start); // Bo is off it before the connection is up
        on_connected(&mut gs, "ann", start);
        on_connected(&mut gs, "bo", start);
        assert_eq!(connected(&gs), ["ann", "bo"]);
        hang_up_on_the_gone(&mut gs, start + GONE_FOR);
        assert_eq!(connected(&gs), ["ann"], "Bo, off the list before the connection came up, is hung up on");
    }

    /// Seen red 2026-12-22: without saying it, "I am not, and the room is mine to be in", left 0, right 1.
    #[test]
    fn a_list_without_me_says_the_join_again() {
        let mut gs = in_crew(&["ann"]);
        gs.profile.profile_public_key = "me".into();
        let (client, sent) = crate::net::ws_client::WsClient::recording_as("Me");
        gs.chat.ws_client = Some(client);
        let joins = || sent.try_iter().filter(|m| m.contains("\"join\"") && m.contains("\"crew\"")).count();
        list(&mut gs, &[("crew", &["me", "ann"])], Instant::now());
        assert_eq!(joins(), 0, "I am on it");
        list(&mut gs, &[("crew", &["ann"])], Instant::now());
        assert_eq!(joins(), 1, "I am not, and the room is mine to be in");
        list(&mut gs, &[("lounge", &[])], Instant::now());
        assert_eq!(joins(), 0, "a room I may not be in is left, not joined again");
    }

    /// Seen red 2026-12-22: with the call not asked about, "the call is not the room's to end", left [].
    #[test]
    fn a_call_with_someone_off_the_list_stands() {
        let start = Instant::now();
        let mut gs = in_crew(&["ann"]);
        gs.calls.call_active = Some(("ann".into(), "Ann".into()));
        list(&mut gs, &[("crew", &["me"])], start);
        hang_up_on_the_gone(&mut gs, start + GONE_FOR);
        assert_eq!(connected(&gs), ["ann"], "the call is not the room's to end");
    }
}
