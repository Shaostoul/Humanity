//! One call after another between the same two people (BUG-458, 2026-12-03): on this machine, two
//! apps and the test forwarder (127.0.0.1 only) ring, connect, hang up and call again, the way
//! the app's own glue drives the manager (engine/call_relay.rs, gui/pages/chat/modals.rs), and
//! every call must connect and carry sound. The operator, testing the phone app against the
//! website on 2026-12-02: after one or two calls, calls stopped working until the app was closed
//! and opened again.

use super::test_forwarder::{Forwarder, Trap};
use super::*;

/// The two apps of a call rig, their forwarder and what each saw.
struct Rig {
    fwd: Forwarder,
    a: WebrtcHandle,
    b: WebrtcHandle,
    _traps: Vec<Trap>,
}

impl Rig {
    /// Two apps, "aa" and "bb", and a forwarder with relayed addresses for `calls` calls.
    fn start(calls: usize) -> Rig {
        let traps: Vec<Trap> = (0..calls * 2).map(|_| Trap::bind()).collect();
        let fwd = Forwarder::start(traps.iter().map(|t| t.addr).collect());
        fwd.add_account("1:a", "pa", "call");
        fwd.add_account("1:b", "pb", "call");
        let a = WebrtcManager::start_on("aa".into(), String::new(), "127.0.0.1:0");
        let b = WebrtcManager::start_on("bb".into(), String::new(), "127.0.0.1:0");
        Rig { fwd, a, b, _traps: traps }
    }

    fn creds(&self, of_a: bool) -> CallCredentials {
        let (peer, user, pass) = if of_a { ("bb", "1:a", "pa") } else { ("aa", "1:b", "pb") };
        CallCredentials {
            scope: CallScope::Call(peer.into()),
            turn_server: self.fwd.addr.to_string(),
            stream: None,
            username: user.into(),
            credential: pass.into(),
            ttl_secs: 3600,
        }
    }

    /// Pass each app's queued call signals to the other (the relay's part), and return the events
    /// both raised: (a's, b's).
    fn pump(&self) -> (Vec<WebrtcEvent>, Vec<WebrtcEvent>) {
        for (from, to, key) in [(&self.a, &self.b, "aa"), (&self.b, &self.a, "bb")] {
            for json in from.poll_outbound() {
                let v: Value = serde_json::from_str(&json).unwrap();
                assert_eq!(v["type"], "webrtc_signal", "a call's signals wear the call envelope: {json}");
                to.submit_voice_signal(key.into(), CALL_ROOM_ID.into(), v["signal_type"].as_str().unwrap().into(), v["data"].clone());
            }
        }
        (self.a.poll_events(), self.b.poll_events())
    }

    /// One call: the caller's offer goes out as the accept arrives, before either side's
    /// credentials (as in the app); both connect and a frame crosses each way. Then both hang up
    /// the way the app does: the connection is closed, then the call's relay is let go.
    fn call(&self, a_calls: bool, n: usize) {
        let (caller, callee_key) = if a_calls { (&self.a, "bb") } else { (&self.b, "aa") };
        caller.offer_to_voice(callee_key.into(), CALL_ROOM_ID.into());
        self.a.use_relay(self.creds(true));
        self.b.use_relay(self.creds(false));
        let payload = vec![0xC0, n as u8, 0xFF, 0xEE];
        let (mut ea, mut eb) = (Vec::new(), Vec::new());
        let (mut a_heard, mut b_heard) = (false, false);
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline && !(a_heard && b_heard) {
            let (na, nb) = self.pump();
            ea.extend(na);
            eb.extend(nb);
            if ea.iter().any(|e| matches!(e, WebrtcEvent::VoiceConnected { .. })) {
                self.a.send_voice("bb".into(), payload.clone());
            }
            if eb.iter().any(|e| matches!(e, WebrtcEvent::VoiceConnected { .. })) {
                self.b.send_voice("aa".into(), payload.clone());
            }
            a_heard = ea.iter().any(|e| matches!(e, WebrtcEvent::VoiceFrame { peer, opus, .. } if peer == "bb" && *opus == payload));
            b_heard = eb.iter().any(|e| matches!(e, WebrtcEvent::VoiceFrame { peer, opus, .. } if peer == "aa" && *opus == payload));
            thread::sleep(Duration::from_millis(10));
        }
        let brief = |events: &[WebrtcEvent]| -> Vec<String> {
            events.iter().filter(|e| !matches!(e, WebrtcEvent::VoiceFrame { .. })).map(|e| format!("{e:?}")).collect()
        };
        assert!(a_heard && b_heard, "call {n} connected and carried sound both ways (a: {:?}, b: {:?}, refused: {:?})", brief(&ea), brief(&eb), self.fwd.refused());
        // Hang up, both sides (modals.rs `hang_up_call`, then engine/call_relay.rs `Step::End`).
        self.a.close_peer("bb".into());
        self.a.end_relay(CallScope::Call("bb".into()));
        self.b.close_peer("aa".into());
        self.b.end_relay(CallScope::Call("aa".into()));
        // Each side hears its connection closed before the next call starts.
        let deadline = Instant::now() + Duration::from_secs(5);
        let (mut a_closed, mut b_closed) = (false, false);
        while Instant::now() < deadline && !(a_closed && b_closed) {
            let (na, nb) = self.pump();
            a_closed |= na.iter().any(|e| matches!(e, WebrtcEvent::Closed { .. }));
            b_closed |= nb.iter().any(|e| matches!(e, WebrtcEvent::Closed { .. }));
            thread::sleep(Duration::from_millis(10));
        }
        assert!(a_closed && b_closed, "call {n} ended on both sides");
    }
}

/// Three calls in a row between the same two people, the caller changing sides: each connects.
#[test]
fn a_second_and_a_third_call_connect_like_the_first() {
    let rig = Rig::start(3);
    rig.call(true, 1);
    rig.call(true, 2);
    rig.call(false, 3);
}

/// A call accepted and hung up between two of the app's ticks: the caller's offer reached the
/// manager (it goes out as the accept arrives), the hang-up closed the peer, and the app never
/// asked for the call's credentials, so it never sends the manager the call's end either. Nothing
/// of that call may stay: the next call to the same person must be offered.
///
/// Seen red 2026-12-03 with `ClosePeer` only removing the peer: "the ended call left its wait for
/// the server behind". (What follows from it was read in the code, not seen in a run: the wait
/// left behind becomes "cannot go through the server" after RELAY_WAIT, and `relay_gate` then
/// refuses the next call's offer to the same person.)
#[test]
fn a_call_hung_up_before_its_credentials_leaves_nothing_for_the_next_one() {
    let (mut mgr, outbound, _events) = test_manager("aa");
    mgr.cmd_offer_to("bb".into(), true, Some(CALL_ROOM_ID.into()));
    assert_eq!(mgr.deferred.len(), 1, "the offer waits for the call's credentials");
    // An early candidate of theirs, kept for the connection that never came to be.
    mgr.cmd_voice_signal(
        "bb".into(),
        CALL_ROOM_ID.into(),
        "ice".into(),
        serde_json::json!({ "candidate": "candidate:1 1 udp 2130706431 203.0.113.7 40000 typ relay raddr 0.0.0.0 rport 0", "sdpMid": "0" }),
    );
    assert_eq!(mgr.early_ice.len(), 1);
    mgr.handle_command(Command::ClosePeer { peer: "bb".into() });
    assert!(mgr.relay.is_none(), "the ended call left its wait for the server behind");
    assert!(mgr.deferred.is_empty() && mgr.early_ice.is_empty(), "nor its offer or their candidates");
    // What the wait left behind turned into, 25 s on (nothing to age when it is gone).
    if let Some(r) = mgr.relay.as_mut() {
        r.since = Instant::now() - RELAY_WAIT;
    }
    mgr.deferred.clear();
    mgr.maybe_drive_relay();
    // The next call to the same person.
    mgr.cmd_offer_to("bb".into(), true, Some(CALL_ROOM_ID.into()));
    assert_eq!(mgr.deferred.len(), 1, "the next call's offer is held for its own credentials ({} waiting)", mgr.deferred.len());
    assert!(outbound.try_recv().is_err(), "nothing is offered before the server's relay is ready");
}

/// A manager whose thread ended says so, so the app can start another (engine/call_relay.rs
/// `replace_ended_manager`). Here the socket cannot open; a panic in the thread ends it the same
/// way. The app-level test, seen red 2026-12-03, is
/// `engine::call_relay::tests::a_manager_whose_thread_ended_is_replaced`.
#[test]
fn a_manager_whose_thread_ended_says_so() {
    let live = WebrtcManager::start_on("aa".into(), String::new(), "127.0.0.1:0");
    let dead = WebrtcManager::start_on("aa".into(), String::new(), "not an address");
    let until = Instant::now() + Duration::from_secs(5);
    while dead.ended_at().is_none() && Instant::now() < until {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(dead.ended_at().is_some(), "a thread that could not open its socket has ended");
    assert!(live.ended_at().is_none(), "a running one has not");
}
