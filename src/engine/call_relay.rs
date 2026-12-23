//! Calls through the server (step E of docs/design/blocking-and-safe-mode.md, section 10f,
//! 2026-10-09): the desktop app's glue between its state, the chat socket and the WebRTC
//! manager. The protocol and its small state machine are src/net/call_relay.rs; the forwarder
//! client and the relay-only connections are src/net/webrtc.rs.
//!
//! Every frame, `pump` works out which call or voice room this app is in (`wanted_scope`), asks
//! the server for that one's credentials, and gives up after `CREDENTIALS_WAIT` when nothing
//! comes. The reply reaches `on_frame` from the message pump's catch-all arm (frame_ws_poll.rs
//! sits at its size budget, so nothing more goes there) and goes to the manager; a refusal is
//! said at once. lib.rs passes the manager's two relay events to `on_event`. Whenever the call
//! or room cannot go through the server, the person is told once (a notice) and the call bar
//! keeps the line (src/gui/pages/chat/call_relay_bar.rs); nothing falls back to a direct
//! connection in the Private mode. `pump` also hands the WebRTC manager the person's call
//! connection mode every frame (10p, src/net/call_connection.rs; the protected setup is always
//! Private): in a Direct mode a call the server cannot relay connects device to device where it
//! can, and the line says so.

use std::time::Instant;

use crate::gui::GuiState;
use crate::net::call_relay::{self, CallScope, Step};
use crate::net::webrtc::WebrtcEvent;

/// The call or voice room this app is in, whose connection must go through the server.
///
/// A 1:1 call once accepted (`call_active`). A voice room once the server's roster lists us in
/// it: the server gives a room's credentials only to someone in its live roster, so asking
/// earlier would be refused. Once asked, the room stays wanted while we are in it, even if a
/// roster update briefly leaves us out (it must not end the room's connections). The desktop
/// app is never in both (Call is off inside a voice room, and a ring there is turned away); if
/// it ever were, the call would win.
pub(crate) fn wanted_scope(gs: &GuiState) -> Option<CallScope> {
    if let Some((peer, _)) = &gs.calls.call_active {
        return Some(CallScope::Call(peer.clone()));
    }
    let room = gs.calls.voice_active_room.as_ref()?;
    let scope = CallScope::Room(room.clone());
    let me = &gs.profile.profile_public_key;
    let listed = gs
        .chat.chat_channels
        .iter()
        .any(|c| &c.id == room && c.voice_participants.iter().any(|(k, _)| k == me));
    (listed || gs.calls.call_relay.scope() == Some(&scope)).then_some(scope)
}

/// Once a frame: ask for the credentials of the call or room the app is in, end the one it
/// left, and give up on an unanswered request. Nothing happens without a WebRTC manager (it
/// rides the chat socket; a new one starts with nothing asked).
pub(crate) fn pump(gs: &mut GuiState) {
    // The caller's ring wait, first: it needs no WebRTC manager (BUG-456).
    ring_out_timeout(gs, Instant::now());
    // Whoever is off the voice room's list and did not come back.
    crate::engine::voice_roster::hang_up_on_the_gone(gs, Instant::now());
    // Whoever's connection was lost while we are both still in the room.
    crate::engine::voice_roster::dial_the_lost(gs, Instant::now());
    // A call that got no connection back is over.
    crate::engine::call_again::give_up(gs, Instant::now());
    // A manager whose thread ended carries no call: its call ends, and a new one takes its place.
    replace_ended_manager(gs, Instant::now());
    // How this person's calls connect (10p): the setting, the protected setup applied, handed to
    // the WebRTC manager (only a change goes down) and to the call UI's lines.
    let mode = effective_call_connection(gs);
    gs.calls.call_relay.set_direct(mode.shows_my_address());
    if gs.calls.webrtc.is_none() {
        gs.calls.call_relay.reset();
        return;
    }
    if let Some(webrtc) = &gs.calls.webrtc {
        let words = crate::net::call_connection::words();
        let public = crate::net::call_connection::public_stun_hosts(mode, &gs.prefs.settings.call_public_stun, words);
        webrtc.set_call_connection(mode, public);
    }
    let wanted = wanted_scope(gs);
    let steps = gs.calls.call_relay.update(wanted, Instant::now());
    for step in steps {
        apply(gs, step);
    }
}

/// How long a WebRTC manager whose thread ended is left in place before a new one is started
/// (engine/frame_net.rs starts one whenever there is none): long enough that a manager that
/// cannot start at all (no socket to be had) is tried a few times a minute, not every frame.
pub(crate) const MANAGER_RESTART_WAIT: std::time::Duration = std::time::Duration::from_secs(3);

/// The WebRTC manager's thread ended (its socket would not open, or it died): the call it
/// carried is over and the person is told (`end_call_without_connection`, as when the chat socket
/// drops), and after [`MANAGER_RESTART_WAIT`] the handle goes, so the frame starts a new manager
/// and the next call, and the voice room the app is in, connect again. Until 2026-12-03 nothing
/// looked: every call's commands went to a thread that was not there, so no call connected again
/// until the chat socket reconnected or the app was closed and opened (BUG-458).
pub(crate) fn replace_ended_manager(gs: &mut GuiState, now: Instant) {
    let Some(ended) = gs.calls.webrtc.as_ref().and_then(|w| w.ended_at()) else { return };
    if gs.calls.call_active.is_some() || !gs.calls.voice_connected_peers.is_empty() {
        log::warn!("WebRTC: the call manager's thread ended; its call is over");
        gs.end_call_without_connection();
    }
    if now.saturating_duration_since(ended) >= MANAGER_RESTART_WAIT {
        log::warn!("WebRTC: starting a new call manager in place of the one that ended");
        gs.calls.webrtc = None;
        // The voice room the app is in: its people are dialled again by the new manager.
        gs.calls.voice_incumbents_captured = false;
    }
}

/// The call connection mode that applies now: the person's choice (Settings > Privacy), except
/// that the protected setup is always Private (src/net/call_connection.rs `effective`).
pub(crate) fn effective_call_connection(gs: &GuiState) -> crate::net::call_connection::CallConnection {
    crate::net::call_connection::effective(gs.prefs.settings.call_connection, crate::engine::protected::is_on(gs))
}

/// A frame the message pump did not handle. True when it was a `call_credentials` reply (taken
/// or dropped here).
pub(crate) fn on_frame(gs: &mut GuiState, frame: &serde_json::Value) -> bool {
    if frame.get("type").and_then(|t| t.as_str()) != Some("call_credentials") {
        return false;
    }
    // A file transfer's credentials (`"file"`, files-showcase.md answer 10) are the transfer's own.
    if crate::engine::file_transfer::on_credentials(gs, frame) {
        return true;
    }
    match call_relay::parse_reply(frame) {
        Some(reply) => {
            if let Some(step) = gs.calls.call_relay.on_reply(reply) {
                apply(gs, step);
            }
        }
        None => log::debug!("call_credentials reply names no single room or call; ignored"),
    }
    true
}

/// The WebRTC manager's word on the connection through the server.
pub(crate) fn on_event(gs: &mut GuiState, ev: WebrtcEvent) {
    match ev {
        // Reached over the stream route (TURN over TLS on port 443, 2026-12-08): said once, and
        // the call bar keeps the line while the call lasts.
        WebrtcEvent::RelayReady { scope, over_stream } => {
            if gs.calls.call_relay.on_ready(&scope, over_stream) {
                if let Some(line) = gs.calls.call_relay.route_line_for(&scope) {
                    gs.shell.pending_notices.push(line.to_string());
                }
            }
        }
        WebrtcEvent::RelayUnavailable { scope, lost } => {
            let news = gs.calls.call_relay.on_unavailable(&scope, lost);
            if !crate::engine::call_again::relay_gone(gs, &scope, Instant::now()) && news {
                if let Some(line) = gs.calls.call_relay.line_for(&scope) {
                    gs.shell.pending_notices.push(line.to_string());
                }
            }
        }
        _ => {}
    }
}

fn apply(gs: &mut GuiState, step: Step) {
    match step {
        Step::Ask(frame) => match gs.chat.ws_client.as_ref().filter(|c| c.is_connected()) {
            Some(client) => client.send(&frame),
            // No socket: the request times out into the line, as if unanswered.
            None => log::debug!("call_credentials not sent: not connected"),
        },
        Step::Use(creds) => {
            if let Some(webrtc) = &gs.calls.webrtc {
                webrtc.use_relay(creds);
            }
        }
        Step::End(scope) => {
            if let Some(webrtc) = &gs.calls.webrtc {
                webrtc.end_relay(scope);
            }
        }
        Step::GaveUp(scope) => {
            // 10f's sentence, or in a Direct mode the line that it goes device to device (10p).
            if !crate::engine::call_again::relay_gone(gs, &scope, Instant::now()) {
                let line = gs.calls.call_relay.line_for(&scope).unwrap_or(call_relay::not_set_up_line());
                gs.shell.pending_notices.push(line.to_string());
            }
            if let Some(webrtc) = &gs.calls.webrtc {
                webrtc.relay_unavailable(scope);
            }
        }
    }
}

/// The caller's ring waits 30 s for an answer (as the website's does), then ends: the callee is
/// told to stop ringing and the caller sees that nobody answered (BUG-456). Checked in [`pump`],
/// which runs on every frame and on every network tick, because a phone draws frames only when
/// something asks (engine/redraw.rs): checked in the drawn frame alone (frame_hud_voice.rs, as it
/// was), an idle phone kept "calling" for ever.
pub(crate) fn ring_out_timeout(gs: &mut GuiState, now: Instant) {
    if gs.calls.call_outgoing_deadline.is_none_or(|deadline| now < deadline) {
        return;
    }
    gs.calls.call_outgoing_deadline = None;
    let Some((key, name)) = gs.calls.call_outgoing.take() else { return };
    if let Some(client) = &gs.chat.ws_client {
        let _ = client.send(
            &serde_json::json!({"type": "voice_call", "from": gs.profile.profile_public_key, "to": key, "action": "hangup"}).to_string(),
        );
    }
    gs.shell.pending_notices.push(humanity_core::i18n::tf("calls.no_answer", &[("name", &name)]));
}

/// The server's answer to a ring: `from` is not connected (relay/handlers/msg_handlers.rs
/// `handle_voice_call`, BUG-456). Our ring to them ends at once, in plain words; an answer from
/// anyone we are not ringing changes nothing (anyone can send this action to us).
pub(crate) fn callee_offline(gs: &mut GuiState, from: &str) {
    if !gs.calls.call_outgoing.as_ref().is_some_and(|(k, _)| k == from) {
        return;
    }
    if let Some((_, name)) = gs.calls.call_outgoing.take() {
        gs.calls.call_outgoing_deadline = None;
        gs.shell.pending_notices.push(humanity_core::i18n::tf("calls.not_online", &[("name", &name)]));
    }
}

/// The line a busy person sees when someone rang while they were in another call or a room.
pub(crate) fn missed_call_line(name: &str) -> String {
    humanity_core::i18n::tf("chat.call_web.missed_busy", &[("name", &name)])
}

/// A ring arrived (the message pump hands it here). Idle: it rings. Busy (in a call, ringing
/// either way, or in a voice room): nothing is sent back and it rings out on the caller's side,
/// the way a blocked caller's ring does, and this person sees a missed-call line instead. An
/// automatic "reject" used to go back, which told a caller who cannot see us online (hidden
/// status, BUG-172) that we were there after all (BUG-177, 2026-10-10).
///
/// True when it rings here (idle, and let through): the caller then raises the call's notice
/// through THE rule (notifications rung 3, `engine/notify.rs` `call`).
pub(crate) fn on_ring(gs: &mut GuiState, from: String, from_name: String) -> bool {
    // Our own "who can reach me" setting for calls (10c), checked here as well as on the relay:
    // a ring that an older or misconfigured server passes on anyway is ignored the way a blocked
    // caller's is (engine/block.rs), with nothing sent back and no line, so it rings out on their
    // side. With no DM store the relay's check stands, as for a DM (engine/reach.rs
    // `file_if_refused`). Group membership is the server's call (10m R8): it rang through, so
    // under "Friends and people in my groups" the caller counts as sharing one with us.
    let shares = crate::engine::reach::LET_THROUGH_SHARES_GROUP;
    if gs.chat.dm_store.as_ref().is_some_and(|s| !s.admits_from(crate::net::reach::ReachKind::Call, &from, shares)) {
        log::info!("call: a ring our call setting does not let through was ignored");
        return false;
    }
    let busy = gs.calls.call_active.is_some() || gs.calls.call_incoming.is_some() || gs.calls.call_outgoing.is_some() || gs.calls.voice_active_room.is_some();
    if busy {
        gs.shell.pending_notices.push(missed_call_line(&from_name));
        false
    } else {
        gs.calls.call_incoming = Some((from, from_name));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::ChatChannel;

    /// BUG-177: a ring while busy sends nothing back (no "reject" that would say we are online)
    /// and leaves a missed-call line; an idle ring rings. Seen red 2026-10-10 with the old
    /// automatic reject put back: "a busy ring sends nothing back".
    #[test]
    fn a_ring_while_busy_rings_out_and_leaves_a_missed_call_line() {
        let mut gs = app();
        let (client, sent) = crate::net::ws_client::WsClient::recording();
        gs.chat.ws_client = Some(client);
        on_ring(&mut gs, "ab".into(), "Ann".into());
        assert_eq!(gs.calls.call_incoming, Some(("ab".into(), "Ann".into())), "an idle ring rings");
        assert!(gs.shell.pending_notices.is_empty());

        on_ring(&mut gs, "cd".into(), "Cy".into());
        assert_eq!(gs.calls.call_incoming, Some(("ab".into(), "Ann".into())), "the first ring is untouched");
        assert!(sent.try_recv().is_err(), "a busy ring sends nothing back");
        assert_eq!(gs.shell.pending_notices, vec![missed_call_line("Cy")]);

        gs.calls.call_incoming = None;
        gs.calls.voice_active_room = Some("12".into());
        on_ring(&mut gs, "ef".into(), "Ed".into());
        assert_eq!(gs.calls.call_incoming, None, "in a voice room counts as busy");
        assert!(sent.try_recv().is_err());
    }
    use crate::net::call_relay::{RelayStatus, not_set_up_line};

    /// BUG-456. A ring nobody answers ends after its 30 s, on a phone too: the wait was checked in
    /// the drawn frame (frame_hud_voice.rs), and a phone draws only when something asks, so an idle
    /// phone kept "calling" for ever. Now the per-tick pump checks it. Seen red before the fix: "the
    /// ring ends after its wait, without a frame".
    #[test]
    fn an_unanswered_ring_ends_in_the_tick_and_says_so() {
        let mut gs = app();
        let (client, sent) = crate::net::ws_client::WsClient::recording();
        gs.chat.ws_client = Some(client);
        gs.calls.call_outgoing = Some(("ab".into(), "Ann".into()));
        gs.calls.call_outgoing_deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(30));
        pump(&mut gs);
        assert!(gs.calls.call_outgoing.is_some(), "still ringing inside its wait");
        gs.calls.call_outgoing_deadline = Some(std::time::Instant::now() - std::time::Duration::from_millis(1));
        pump(&mut gs); // no WebRTC manager: the tick a sleeping phone runs
        assert_eq!(gs.calls.call_outgoing, None, "the ring ends after its wait, without a frame");
        assert_eq!(gs.calls.call_outgoing_deadline, None);
        let frame: serde_json::Value = serde_json::from_str(&sent.try_recv().expect("the callee is told to stop ringing")).unwrap();
        assert_eq!((frame["type"].as_str(), frame["to"].as_str(), frame["action"].as_str()), (Some("voice_call"), Some("ab"), Some("hangup")));
        assert_eq!(gs.shell.pending_notices, vec![humanity_core::i18n::tf("calls.no_answer", &[("name", &"Ann")])], "and the caller is told");
    }

    /// BUG-456. The server answers a ring to someone not connected (who does not hide their
    /// presence) with `voice_call offline` from them: the ring ends at once and says so. Seen red
    /// before the fix: "the ring ends at once" (the action was ignored and the phone kept calling).
    #[test]
    fn a_ring_to_someone_offline_ends_at_once_and_says_so() {
        crate::config::keep_saves_off_disk();
        let mut gs = app();
        gs.servers.server_url = "ws://127.0.0.1:9/ws".into();
        gs.calls.call_outgoing = Some(("ab".into(), "Ann".into()));
        gs.calls.call_outgoing_deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(30));
        let mut world = hecs::World::new();
        let mut out = Vec::new();
        // From someone else: not this ring's answer.
        let other = serde_json::json!({"type": "voice_call", "from": "cd", "from_name": "Cy", "to": "me", "action": "offline"});
        crate::engine::frame_ws_poll::on_frame(&mut gs, &mut world, &|_| true, &other, "", 0.0, &mut out);
        assert!(gs.calls.call_outgoing.is_some(), "another person's answer leaves this ring alone");
        let frame = serde_json::json!({"type": "voice_call", "from": "ab", "from_name": "Ann", "to": "me", "action": "offline"});
        crate::engine::frame_ws_poll::on_frame(&mut gs, &mut world, &|_| true, &frame, "", 0.0, &mut out);
        assert_eq!(gs.calls.call_outgoing, None, "the ring ends at once");
        assert_eq!(gs.calls.call_outgoing_deadline, None);
        assert_eq!(gs.shell.pending_notices, vec![humanity_core::i18n::tf("calls.not_online", &[("name", &"Ann")])], "in plain words");
    }

    fn app() -> GuiState {
        let mut gs = GuiState::default();
        gs.profile.profile_public_key = "me".into();
        gs
    }

    /// A call is wanted once accepted; a voice room once the roster lists us, and then while we
    /// stay in it. Seen red 2026-10-09 with the roster check dropped (a room wanted at the
    /// click): "not before the roster lists us".
    #[test]
    fn the_call_or_room_the_app_is_in() {
        let mut gs = app();
        assert_eq!(wanted_scope(&gs), None);
        gs.calls.voice_active_room = Some("12".into());
        gs.chat.chat_channels.push(ChatChannel { id: "12".into(), ..Default::default() });
        assert_eq!(wanted_scope(&gs), None, "not before the roster lists us");
        gs.chat.chat_channels[0].voice_participants = vec![("me".into(), "Me".into())];
        let room = CallScope::Room("12".into());
        assert_eq!(wanted_scope(&gs), Some(room.clone()));

        // Asked once; a roster update that leaves us out does not end it.
        gs.calls.call_relay.update(Some(room.clone()), Instant::now());
        gs.chat.chat_channels[0].voice_participants.clear();
        assert_eq!(wanted_scope(&gs), Some(room.clone()), "still in the room");
        gs.calls.voice_active_room = None;
        assert_eq!(wanted_scope(&gs), None, "left");

        gs.calls.call_active = Some(("ab".into(), "Ab".into()));
        assert_eq!(wanted_scope(&gs), Some(CallScope::Call("ab".into())));
    }

    /// A reply reaches the state machine through `on_frame`; a refusal is said once, at once.
    /// Seen red 2026-10-09 with `on_frame` returning before the refusal was handed on: "the
    /// line is said".
    #[test]
    fn a_refusal_is_said_once() {
        let mut gs = app();
        let call = CallScope::Call("ab".into());
        gs.calls.call_relay.update(Some(call.clone()), Instant::now());
        let refusal = serde_json::json!({ "type": "call_credentials", "call": "ab", "refused": true });
        assert!(on_frame(&mut gs, &refusal));
        assert_eq!(gs.shell.pending_notices, vec![not_set_up_line().to_string()], "the line is said");
        assert_eq!(gs.calls.call_relay.status_of(&call), Some(RelayStatus::Unavailable));
        assert!(on_frame(&mut gs, &refusal));
        assert_eq!(gs.shell.pending_notices.len(), 1, "once");
        assert!(!on_frame(&mut gs, &serde_json::json!({ "type": "reports" })), "not ours");

        // The forwarder failing later is not said again.
        on_event(&mut gs, WebrtcEvent::RelayUnavailable { scope: call, lost: false });
        assert_eq!(gs.shell.pending_notices.len(), 1);
    }

    /// The person's call connection reaches the call UI every frame (10p), and the protected
    /// setup turns it back to Private whatever was chosen. Seen red 2026-10-22 with `pump`
    /// passing the chosen mode unchanged: "the protected setup is always Private".
    #[test]
    fn the_call_connection_reaches_the_call_ui_and_the_protected_setup_is_private() {
        use crate::net::call_connection::CallConnection;
        let mut gs = app();
        pump(&mut gs);
        assert!(!gs.calls.call_relay.direct(), "Private by default");
        gs.prefs.settings.call_connection = CallConnection::Direct;
        pump(&mut gs);
        assert!(gs.calls.call_relay.direct(), "Direct reaches the call UI");
        assert_eq!(effective_call_connection(&gs), CallConnection::Direct);
        gs.chat.protected.setup.on = true;
        pump(&mut gs);
        assert!(!gs.calls.call_relay.direct(), "the protected setup is always Private");
        assert_eq!(effective_call_connection(&gs), CallConnection::Private);
    }

    /// The manager's failure is said once, as the network or the relay, never the server's setup
    /// (credentials came); no manager, nothing in hand. Seen red 2026-12-08 with `on_unavailable`
    /// setting `Unavailable` as before `RelayStatus::Unreachable`: the notice was 10f's "Calls go
    /// through the server to keep your address private; this server is not set up for that yet."
    #[test]
    fn the_forwarder_failing_is_said_and_a_lost_socket_forgets() {
        let mut gs = app();
        let room = CallScope::Room("12".into());
        gs.calls.call_relay.update(Some(room.clone()), Instant::now());
        let granted = serde_json::json!({
            "type": "call_credentials", "room": "12",
            "urls": ["turn:127.0.0.1:3478?transport=udp"], "username": "1:x", "credential": "c", "ttl": 3600
        });
        assert!(on_frame(&mut gs, &granted));
        assert_eq!(gs.calls.call_relay.status_of(&room), Some(RelayStatus::Connecting));
        on_event(&mut gs, WebrtcEvent::RelayUnavailable { scope: room.clone(), lost: false });
        assert_eq!(gs.shell.pending_notices, vec![humanity_core::i18n::t("calls.unreachable_line").to_string()]);
        assert_ne!(gs.shell.pending_notices[0], not_set_up_line(), "not blamed on the server's setup");
        pump(&mut gs); // no WebRTC manager (the socket went away)
        assert_eq!(gs.calls.call_relay.scope(), None, "forgotten with the manager");
    }

    /// A call that reached the forwarder over the stream route (TURN over TLS on port 443, because
    /// the network gave UDP no answer) is said once, and its line stays for the call bar; one over
    /// UDP says nothing. Seen red 2026-12-08 with `on_event` dropping `over_stream`: "said once:
    /// left: []".
    #[test]
    fn a_call_over_the_stream_route_is_said_once() {
        let mut gs = app();
        let call = CallScope::Call("ab".into());
        gs.calls.call_relay.update(Some(call.clone()), Instant::now());
        let granted = serde_json::json!({
            "type": "call_credentials", "call": "ab",
            "urls": ["turn:127.0.0.1:3478?transport=udp", "turns:turn.example.org:443?transport=tcp"],
            "username": "1:x", "credential": "c", "ttl": 3600
        });
        assert!(on_frame(&mut gs, &granted));
        on_event(&mut gs, WebrtcEvent::RelayReady { scope: call.clone(), over_stream: true });
        let line = humanity_core::i18n::t("calls.route_tls_line");
        assert_eq!(gs.shell.pending_notices, vec![line.to_string()], "said once");
        on_event(&mut gs, WebrtcEvent::RelayReady { scope: call.clone(), over_stream: true });
        assert_eq!(gs.shell.pending_notices.len(), 1, "once");
        assert_eq!(gs.calls.call_relay.route_line_for(&call), Some(line), "the call bar keeps it");
        assert_eq!(gs.calls.call_relay.line_for(&call), None, "and it is no warning");

        let mut udp = app();
        udp.calls.call_relay.update(Some(call.clone()), Instant::now());
        assert!(on_frame(&mut udp, &granted));
        on_event(&mut udp, WebrtcEvent::RelayReady { scope: call.clone(), over_stream: false });
        assert!(udp.shell.pending_notices.is_empty(), "over UDP nothing is said");
        assert_eq!(udp.calls.call_relay.route_line_for(&call), None);
    }

    /// BUG-458: when the person disconnects, or the chat socket drops before a call has connected, the
    /// WebRTC manager goes with it, so the call ends here and the person is told; nobody
    /// stays "connected". (One that has connected outlives a drop: call_again.rs, BUG-679.) Seen red 2026-12-03 before `end_call_without_connection`: "the call
    /// ends with the connection" (the app stayed in a call with nothing behind it, busy to every
    /// ring).
    #[test]
    fn a_call_ends_when_its_connection_goes() {
        for (drop_it, connected) in [(GuiState::active_socket_dropped as fn(&mut GuiState), false), (GuiState::disconnect_active, true)] {
            let mut gs = GuiState::default();
            gs.calls.call_active = Some(("ab".into(), "Ann".into()));
            gs.calls.call_muted = true;
            if connected {
                gs.calls.voice_connected_peers.insert("ab".into());
            }
            gs.chat.ws_manually_disconnected = true; // no reconnect countdown in a test
            drop_it(&mut gs);
            assert_eq!(gs.calls.call_active, None, "the call ends with the connection");
            assert!(gs.calls.voice_connected_peers.is_empty() && !gs.calls.call_muted);
            assert!(gs.calls.webrtc.is_none(), "the manager goes with the socket");
            assert_eq!(gs.shell.pending_notices, vec!["The call with Ann ended: the connection was lost.".to_string()]);
            // Idle again: the next ring rings.
            assert!(on_ring(&mut gs, "ab".into(), "Ann".into()), "the next ring rings");
        }
        // A ring either way is left alone: it can still be answered on the next connection.
        let mut gs = GuiState::default();
        gs.calls.call_incoming = Some(("ab".into(), "Ann".into()));
        gs.chat.ws_manually_disconnected = true;
        gs.active_socket_dropped();
        assert!(gs.calls.call_incoming.is_some() && gs.shell.pending_notices.is_empty());
    }

    /// BUG-458: a WebRTC manager whose thread ended is noticed: its call ends at once, and after
    /// `MANAGER_RESTART_WAIT` the handle goes so the frame starts a new one. Seen red 2026-12-03
    /// with `replace_ended_manager` doing nothing: "the call a dead manager carried ends".
    #[test]
    fn a_manager_whose_thread_ended_is_replaced() {
        let mut gs = GuiState::default();
        // A manager that cannot open its socket: its thread ends at once.
        let dead = crate::net::webrtc::WebrtcManager::start_on("me".into(), String::new(), "not an address");
        let until = Instant::now() + std::time::Duration::from_secs(5);
        while dead.ended_at().is_none() && Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let ended = dead.ended_at().expect("the thread ended");
        gs.calls.webrtc = Some(dead);
        gs.calls.call_active = Some(("ab".into(), "Ann".into()));
        gs.calls.voice_connected_peers.insert("ab".into());
        gs.calls.voice_incumbents_captured = true;
        replace_ended_manager(&mut gs, ended);
        assert_eq!(gs.calls.call_active, None, "the call a dead manager carried ends");
        assert_eq!(gs.shell.pending_notices.len(), 1, "and the person is told, once");
        assert!(gs.calls.webrtc.is_some(), "not replaced at once (a manager that cannot start is not retried every frame)");
        replace_ended_manager(&mut gs, ended + MANAGER_RESTART_WAIT);
        assert!(gs.calls.webrtc.is_none(), "after the wait the handle goes, and the frame starts a new manager");
        assert!(!gs.calls.voice_incumbents_captured, "a voice room's people are dialled again");
        assert_eq!(gs.shell.pending_notices.len(), 1);
        // A live manager is left alone.
        gs.calls.webrtc = Some(crate::net::webrtc::WebrtcManager::start_on("me".into(), String::new(), "127.0.0.1:0"));
        replace_ended_manager(&mut gs, Instant::now() + MANAGER_RESTART_WAIT);
        assert!(gs.calls.webrtc.is_some(), "a running manager stays");
    }
}
