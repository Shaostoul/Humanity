//! A one-to-one call outlives a lost connection (2026-12-22).
//!
//! A call whose connection worked and was lost stays up: the call bar says it is connecting again, one
//! of the two dials (the waits and their order are a voice room's, voice_roster.rs), and a call that
//! gets no connection within [`GIVE_UP`] ends, in words, with the other side told. Until then the first
//! drop ended it: without a word here, and after ten seconds of it on the website, whose half is
//! web/chat/chat-voice-calls.js `callConnectionLost`.
//!
//! A call that never connected has nothing to make again and ends at once. So does one whose road
//! through the server is gone ([`relay_gone`]): in the Private mode nothing else carries it.

use std::time::{Duration, Instant};

use crate::gui::GuiState;
use crate::net::call_relay::CallScope;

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

/// The server's call relay can no longer be reached: a call with no connection left is over, unless it
/// may go device to device (a Direct mode).
pub(crate) fn relay_gone(gs: &mut GuiState, scope: &CallScope) {
    let CallScope::Call(peer) = scope else { return };
    let direct = super::call_relay::effective_call_connection(gs).shows_my_address();
    if is_mine(gs, peer) && !direct && !gs.calls.voice_connected_peers.contains(peer) {
        end(gs);
    }
}

/// End a call that has been without a connection for [`GIVE_UP`]. Run with the calls' other waits
/// (call_relay.rs `pump`), on every frame and every network tick.
pub(crate) fn give_up(gs: &mut GuiState, now: Instant) {
    if gs.calls.call_active.is_none() {
        gs.calls.call_lost_since = None;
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

    /// Seen red 2026-12-22, one question taken out at a time: "nothing else carries a Private call",
    /// "one still connected goes on", "a Direct one may go device to device".
    #[test]
    fn a_call_whose_road_through_the_server_is_gone_ends() {
        let start = Instant::now();
        let scope = CallScope::Call("bo".into());
        for (mode, lost, ends, why) in [
            (CallConnection::Private, true, true, "nothing else carries a Private call"),
            (CallConnection::Private, false, false, "one still connected goes on"),
            (CallConnection::Direct, true, false, "a Direct one may go device to device"),
        ] {
            let (mut gs, _sent) = in_a_call("ann", "bo", start);
            gs.prefs.settings.call_connection = mode;
            if lost {
                closed(&mut gs, "bo", start);
            }
            super::super::call_relay::on_event(&mut gs, crate::net::webrtc::WebrtcEvent::RelayUnavailable { scope: scope.clone(), lost: true });
            assert_eq!(!is_mine(&gs, "bo"), ends, "{why}");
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
        super::super::call_relay::pump(&mut gs);
        assert!(gs.calls.call_lost_since.is_none());
    }
}
