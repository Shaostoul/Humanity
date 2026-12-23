//! A one-to-one call outlives a lost connection (2026-12-22).
//!
//! A call whose connection worked and was lost stays up: the call bar says it is connecting again, one
//! of the two dials (the waits and their order are a voice room's, voice_roster.rs), and a call that
//! gets no connection within [`GIVE_UP`] ends, in words, with the other side told. Until then the first
//! drop ended it: without a word here, and after ten seconds of it on the website, whose half is
//! web/chat/chat-voice-calls.js `callConnectionLost`.
//!
//! A call that never connected has nothing to make again and ends at once.
//!
//! The chat connection carries the call's signals, not its sound, so a call outlives that too
//! ([`outlives_the_chat_connection`]): a server that restarts, or a phone that changes networks. On the
//! next one this side says `resume` ([`resume_frame`]), and nobody is dialled until the server says the
//! call is open there ([`resumed`]): after a restart it knows no calls, and opens this one again once
//! both have said it (relay handlers/reach.rs `resume_call`).

use std::time::{Duration, Instant};

use crate::gui::GuiState;
use crate::net::call_relay::CallScope;
use super::voice_roster::DIAL_SECOND;

/// How long a call whose connection was lost is given to connect again (the website's `CALL_GIVE_UP_MS`).
pub(crate) const GIVE_UP: Duration = Duration::from_secs(30);

/// Whether `peer` is the person I am in a call with.
pub(crate) fn is_mine(gs: &GuiState, peer: &str) -> bool {
    gs.calls.call_active.as_ref().is_some_and(|(k, _)| k == peer)
}

/// The call's connection to `peer` is gone; `worked` when it had come up. True when it is to be made
/// again (voice_roster.rs `on_closed` sets the wait); a call that never connected ends here.
pub(crate) fn on_closed(gs: &mut GuiState, worked: bool, now: Instant) -> bool {
    if !worked && gs.calls.call_lost_since.is_none() {
        end(gs);
        return false;
    }
    gs.calls.call_lost_since.get_or_insert(now);
    true
}

/// The server cannot carry `scope` just now. True for a call that is connecting again: it is tried once
/// more in a while, and nothing is said meanwhile that the call bar does not say already.
pub(crate) fn relay_gone(gs: &mut GuiState, scope: &CallScope, now: Instant) -> bool {
    let CallScope::Call(peer) = scope else { return false };
    let again = is_mine(gs, peer) && gs.calls.call_lost_since.is_some();
    if again {
        gs.calls.voice_redial.entry(peer.clone()).or_insert(now + DIAL_SECOND);
    }
    again
}

/// The chat connection dropped (gui/connections.rs `active_socket_dropped`). True for a call that has
/// been connected: it goes on without it, and so does the manager that carries it.
pub(crate) fn outlives_the_chat_connection(gs: &mut GuiState) -> bool {
    if !gs.calls.call_active.as_ref().is_some_and(|(peer, _)| has_worked(gs, peer)) {
        return false;
    }
    gs.calls.call_away = Some(server(gs));
    gs.calls.call_relay.chat_connection_gone();
    true
}

/// Signed in on a new chat connection: what to tell the server about a call the last one left going.
/// Nothing on another server than the call's.
pub(crate) fn resume_frame(gs: &GuiState, first_on_socket: bool) -> Option<String> {
    let calls_server = gs.calls.call_away.as_ref().filter(|_| first_on_socket)?;
    let (peer, _) = gs.calls.call_active.as_ref().filter(|_| *calls_server == server(gs))?;
    let me = &gs.profile.profile_public_key;
    Some(serde_json::json!({ "type": "voice_call", "from": me, "to": peer, "action": "resume" }).to_string())
}

/// The server's word (`voice_call` `resume`) that the call with `from` is open there. A connection lost
/// meanwhile is made again now.
pub(crate) fn resumed(gs: &mut GuiState, from: &str, now: Instant) {
    if !is_mine(gs, from) {
        return;
    }
    gs.calls.call_away = None;
    if gs.calls.call_lost_since.is_some() {
        start_over(gs, from); // an offer already sent may have reached nobody
        let mine_first = gs.profile.profile_public_key.as_str() < from;
        gs.calls.voice_redial.insert(from.to_string(), if mine_first { now } else { now + DIAL_SECOND });
    }
}

/// Before the call's connection to `peer` is made again, by my offer or by theirs: when what the server
/// gave for the last one can no longer carry one, let it go. The pump asks for it anew.
pub(crate) fn before_an_offer(gs: &mut GuiState, peer: &str) {
    if is_mine(gs, peer) && has_worked(gs, peer) && gs.calls.call_relay.spent() {
        start_over(gs, peer);
    }
}

/// Let go of everything the manager holds for the call with `peer`.
fn start_over(gs: &mut GuiState, peer: &str) {
    if let Some(webrtc) = &gs.calls.webrtc {
        webrtc.close_peer(peer.to_string());
    }
    gs.calls.call_relay.reset();
}

/// Whether the call with `peer` is, or has been, connected.
fn has_worked(gs: &GuiState, peer: &str) -> bool {
    gs.calls.voice_connected_peers.contains(peer) || gs.calls.call_lost_since.is_some()
}

/// The server the chat is connected to.
fn server(gs: &GuiState) -> String {
    crate::gui::pages::chat::norm_server_url(&gs.chat.connected_server_url)
}

/// End a call that has been without a connection for [`GIVE_UP`]. Run with the calls' other waits
/// (call_relay.rs `pump`), on every frame and every network tick.
pub(crate) fn give_up(gs: &mut GuiState, now: Instant) {
    if gs.calls.call_active.is_none() {
        gs.calls.call_lost_since = None;
        gs.calls.call_away = None;
    }
    if gs.calls.call_lost_since.is_some_and(|since| now.saturating_duration_since(since) >= GIVE_UP) {
        end(gs);
    }
}

/// The call is over, and both sides are told.
fn end(gs: &mut GuiState) {
    let Some((_, name)) = gs.calls.call_active.clone() else { return };
    crate::gui::pages::chat::hang_up_call(gs);
    gs.calls.call_lost_since = None;
    gs.shell.pending_notices.push(humanity_core::i18n::tf("calls.ended_disconnected", &[("name", &name)]));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::voice_roster::{dial_the_lost, on_closed as closed, on_connected as connected};
    use crate::net::call_connection::CallConnection;

    /// `me` in a call with `peer`, connected, with a call manager of its own that connects device to
    /// device; and what the app sends the server.
    fn in_a_call(me: &str, peer: &str, now: Instant) -> (GuiState, std::sync::mpsc::Receiver<String>) {
        let mut gs = GuiState::default();
        gs.profile.profile_public_key = me.into();
        gs.prefs.settings.call_connection = CallConnection::Direct;
        let webrtc = crate::net::webrtc::WebrtcManager::start_on(me.into(), String::new(), "127.0.0.1:0");
        webrtc.set_call_connection(CallConnection::Direct, Vec::new());
        gs.calls.webrtc = Some(webrtc);
        let (client, sent) = crate::net::ws_client::WsClient::recording_as("Me");
        gs.chat.ws_client = Some(client);
        gs.calls.call_active = Some((peer.into(), "Bo".into()));
        connected(&mut gs, peer, now);
        (gs, sent)
    }

    /// Whom the manager has offered a call's connection to, heard for up to `wait`.
    fn dialled(gs: &GuiState, wait: Duration) -> Option<String> {
        let until = Instant::now() + wait;
        while Instant::now() < until {
            for said in gs.calls.webrtc.as_ref().unwrap().poll_outbound() {
                let v: serde_json::Value = serde_json::from_str(&said).unwrap();
                if v["type"] == "webrtc_signal" && v["signal_type"] == "offer" {
                    return v["to"].as_str().map(str::to_string);
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        None
    }

    fn hung_up(sent: &std::sync::mpsc::Receiver<String>) -> bool {
        sent.try_iter().any(|m| m.contains("\"voice_call\"") && m.contains("\"hangup\""))
    }

    const SOON: Duration = Duration::from_secs(10);

    /// Seen red 2026-12-22 with the first drop ending the call, as before: "the call is still on".
    #[test]
    fn a_call_whose_connection_is_lost_is_made_again() {
        let start = Instant::now();
        // My key is the smaller: I dial after two seconds. Mine is the larger: after eight.
        for (me, peer, wait) in [("ann", "bo", 2), ("cy", "bo", 8)] {
            let (mut gs, sent) = in_a_call(me, peer, start);
            closed(&mut gs, peer, start);
            assert!(is_mine(&gs, peer), "the call is still on");
            dial_the_lost(&mut gs, start + Duration::from_millis(wait * 1000 - 1));
            assert_eq!(dialled(&gs, Duration::from_millis(300)), None, "{me}: not yet");
            dial_the_lost(&mut gs, start + Duration::from_secs(wait));
            assert_eq!(dialled(&gs, SOON).as_deref(), Some(peer), "{me} dials again");
            // The new connection comes to nothing: once more. Then one comes up, and the call goes on.
            closed(&mut gs, peer, start + Duration::from_secs(12));
            assert!(is_mine(&gs, peer) && gs.calls.voice_redial.contains_key(peer), "{me}: tried again");
            connected(&mut gs, peer, start + Duration::from_secs(20));
            give_up(&mut gs, start + GIVE_UP * 3);
            assert!(is_mine(&gs, peer), "a call connected again goes on");
            assert!(!hung_up(&sent) && gs.shell.pending_notices.is_empty());
        }
    }

    /// Seen red 2026-12-22 with no end to the wait: "the call is over", left true.
    #[test]
    fn a_call_that_gets_no_connection_back_ends_and_says_so() {
        let start = Instant::now();
        let (mut gs, sent) = in_a_call("ann", "bo", start);
        gs.calls.call_muted = true;
        closed(&mut gs, "bo", start);
        closed(&mut gs, "bo", start + Duration::from_secs(20)); // a new one that came to nothing: the same loss
        give_up(&mut gs, start + GIVE_UP - Duration::from_millis(1));
        assert!(is_mine(&gs, "bo") && !hung_up(&sent), "it has its time");
        give_up(&mut gs, start + GIVE_UP);
        assert!(!is_mine(&gs, "bo"), "the call is over");
        assert!(hung_up(&sent), "Bo is told");
        assert_eq!(gs.shell.pending_notices, vec!["The call with Bo ended: the connection was lost.".to_string()]);
        assert!(!gs.calls.call_muted && gs.calls.call_lost_since.is_none(), "the next call starts clean");
        dial_the_lost(&mut gs, start + GIVE_UP * 2);
        assert_eq!(dialled(&gs, Duration::from_millis(300)), None, "and nobody is dialled any more");
    }

    /// Seen red 2026-12-22 with every closed connection made again: "there was nothing to make again".
    #[test]
    fn a_call_that_never_connected_ends_at_once() {
        let start = Instant::now();
        let (mut gs, sent) = in_a_call("ann", "bo", start);
        gs.calls.voice_connected_peers.clear();
        closed(&mut gs, "bo", start);
        assert!(!is_mine(&gs, "bo") && gs.calls.voice_redial.is_empty(), "there was nothing to make again");
        assert!(hung_up(&sent) && gs.shell.pending_notices.len() == 1);
    }

    /// Every credentials request sent since the last look.
    fn asked(sent: &std::sync::mpsc::Receiver<String>) -> usize {
        sent.try_iter().filter(|m| m.contains("\"call_credentials\"")).count()
    }

    /// The server's road is gone, or it refuses, while the call connects again: tried again in a while,
    /// with new credentials, and without a line about how this server is set up.
    ///
    /// Seen red 2026-12-22 four ways: the line said, no second try, the refused credentials kept, and a
    /// first offer that asked twice.
    #[test]
    fn a_call_connecting_again_asks_the_server_once_more() {
        use super::super::call_relay::{on_event, on_frame, pump};
        let (start, scope) = (Instant::now(), CallScope::Call("bo".into()));
        let gone = || crate::net::webrtc::WebrtcEvent::RelayUnavailable { scope: CallScope::Call("bo".into()), lost: true };
        let refusal = serde_json::json!({ "type": "call_credentials", "call": "bo", "refused": true });
        for refused in [false, true] {
            let (mut gs, sent) = in_a_call("ann", "bo", start);
            gs.prefs.settings.call_connection = CallConnection::Private;
            pump(&mut gs);
            assert_eq!(asked(&sent), 1);
            closed(&mut gs, "bo", start);
            gs.calls.voice_redial.clear(); // the first try is under way
            if refused {
                on_frame(&mut gs, &refusal);
            } else {
                on_event(&mut gs, gone());
            }
            assert!(is_mine(&gs, "bo") && gs.shell.pending_notices.is_empty(), "refused {refused}: nothing is said");
            assert!(gs.calls.voice_redial.contains_key("bo"), "refused {refused}: tried again");
            assert!(gs.calls.call_relay.spent());
            pump(&mut gs);
            assert_eq!(asked(&sent), 0, "refused {refused}: not over and over");
            dial_the_lost(&mut gs, start + DIAL_SECOND * 2);
            pump(&mut gs);
            assert_eq!(asked(&sent), 1, "refused {refused}: the next try has new credentials");
        }
        // A call making its first connection is told, as before.
        let (mut gs, sent) = in_a_call("ann", "bo", start);
        gs.calls.voice_connected_peers.clear();
        gs.prefs.settings.call_connection = CallConnection::Private;
        pump(&mut gs);
        on_frame(&mut gs, &refusal);
        assert_eq!(gs.shell.pending_notices.len(), 1, "the person is told why it cannot connect");
        before_an_offer(&mut gs, "bo");
        assert_eq!(gs.calls.call_relay.scope(), Some(&scope), "and their first offer asks for nothing again");
        assert_eq!(asked(&sent), 1);
    }

    /// The server restarts, or this device changes networks.
    ///
    /// Seen red 2026-12-22 with each part taken out: the call ending with the chat, someone dialled with
    /// no server to pass it on, `resume` said on every list of who is here and on another server, anybody's
    /// word taken for the other person's, nobody dialled at the word, and both dialling at once.
    #[test]
    fn a_call_goes_on_when_the_chat_connection_drops() {
        use super::super::call_relay::pump;
        let start = Instant::now();
        // My key is the smaller: I dial as soon as the server has the call open. Mine is the larger: after eight.
        for (me, peer, wait) in [("ann", "bo", Duration::ZERO), ("cy", "bo", DIAL_SECOND)] {
            let (mut gs, sent) = in_a_call(me, peer, start);
            gs.chat.connected_server_url = "https://one.example".into();
            pump(&mut gs);
            assert_eq!(asked(&sent), 1);
            gs.chat.ws_manually_disconnected = true; // no reconnect countdown in a test
            gs.active_socket_dropped();
            assert!(is_mine(&gs, peer) && gs.calls.voice_connected_peers.contains(peer), "the call goes on");
            assert!(gs.calls.webrtc.is_some() && gs.shell.pending_notices.is_empty(), "with what carries it");
            // Its own connection went too. Nobody is dialled: no signal would reach them.
            closed(&mut gs, peer, start);
            dial_the_lost(&mut gs, start + DIAL_SECOND);
            assert_eq!(dialled(&gs, Duration::from_millis(300)), None, "{me}: not without a server to pass it on");

            let (client, sent) = crate::net::ws_client::WsClient::recording_as("Me");
            gs.chat.ws_client = Some(client);
            pump(&mut gs);
            assert_eq!(asked(&sent), 0, "nor is a server asked that may not know the call");
            assert_eq!(resume_frame(&gs, false), None, "said once on each connection");
            let said: serde_json::Value = serde_json::from_str(&resume_frame(&gs, true).expect("said")).unwrap();
            assert_eq!((&said["type"], &said["action"], &said["to"]), (&"voice_call".into(), &"resume".into(), &peer.into()));
            gs.chat.connected_server_url = "https://two.example".into();
            assert_eq!(resume_frame(&gs, true), None, "another server knows nothing of it");

            let now = start + DIAL_SECOND * 2;
            resumed(&mut gs, "someone", now);
            assert!(gs.calls.call_away.is_some(), "a word about somebody else's call is not this one's");
            resumed(&mut gs, peer, now);
            if wait > Duration::ZERO {
                dial_the_lost(&mut gs, now + wait - Duration::from_millis(1));
                assert_eq!(dialled(&gs, Duration::from_millis(300)), None, "{me}: the other first");
            }
            dial_the_lost(&mut gs, now + wait);
            assert_eq!(dialled(&gs, SOON).as_deref(), Some(peer), "{me} dials again");
            pump(&mut gs);
            assert_eq!(asked(&sent), 1, "with credentials of the new connection's");
        }
    }

    /// The call's own connection is noticed as lost only after the chat is back.
    ///
    /// Seen red 2026-12-22 with the old credentials still counted as good: left 0, right 1.
    #[test]
    fn what_an_earlier_chat_connection_gave_carries_no_new_offer() {
        use super::super::call_relay::pump;
        let start = Instant::now();
        for theirs in [false, true] {
            let (mut gs, sent) = in_a_call("ann", "bo", start);
            pump(&mut gs);
            before_an_offer(&mut gs, "bo");
            pump(&mut gs);
            assert_eq!(asked(&sent), 1, "good for another while its chat connection stands");
            gs.chat.ws_manually_disconnected = true;
            gs.active_socket_dropped();
            let (client, sent) = crate::net::ws_client::WsClient::recording_as("Me");
            gs.chat.ws_client = Some(client);
            resumed(&mut gs, "bo", start);
            pump(&mut gs);
            assert_eq!((asked(&sent), gs.calls.voice_redial.len()), (0, 0), "a call still connected is left alone");
            if theirs {
                before_an_offer(&mut gs, "bo");
            } else {
                closed(&mut gs, "bo", start);
                dial_the_lost(&mut gs, start + DIAL_SECOND);
            }
            pump(&mut gs);
            assert_eq!(asked(&sent), 1, "their offer {theirs}: new credentials for the new connection");
        }
    }

    /// Seen red 2026-12-22 with the pump not asking: left true.
    #[test]
    fn the_calls_pump_gives_up() {
        let (mut gs, _sent) = in_a_call("ann", "bo", Instant::now());
        let Some(long_ago) = Instant::now().checked_sub(GIVE_UP) else { return };
        gs.calls.call_lost_since = Some(long_ago);
        super::super::call_relay::pump(&mut gs);
        assert!(!is_mine(&gs, "bo"));
        // Hung up while it was connecting again: the next call has its own time.
        gs.calls.call_lost_since = Some(long_ago);
        gs.calls.call_away = Some(String::new());
        super::super::call_relay::pump(&mut gs);
        assert!(gs.calls.call_lost_since.is_none() && gs.calls.call_away.is_none());
    }
}
