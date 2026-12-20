//! The live voice session across calls (BUG-458, 2026-12-03): one session per call or voice room,
//! each on its own thread, one after another for as long as the app runs. The operator, testing the
//! phone app against the website on 2026-12-02: after one or two calls, calls stopped working until
//! the app was closed and opened again.
//!
//! The session bodies here stand in for `run_voice_session` (which needs a microphone and a
//! speaker): each loops while its session is wanted, as the real one does, and one takes a while
//! to "close its devices" after it is stopped, as a phone's audio does.

use super::*;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Start a session whose body is `body`, as `start_voice_session` starts the real one. False
/// when a session was live already.
fn start(body: impl FnOnce(&SessionLive) -> Result<(), String> + Send + 'static) -> bool {
    match begin_voice_session() {
        Some(number) => {
            spawn_voice_session(number, body);
            true
        }
        None => false,
    }
}

/// Wait until `done`, at most five seconds; whether it came.
fn wait(done: impl Fn() -> bool) -> bool {
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    done()
}

/// A session body that counts its turns in `beats` while it is wanted.
fn beating(beats: Arc<AtomicUsize>) -> impl FnOnce(&SessionLive) -> Result<(), String> + Send + 'static {
    move |live| {
        while live.wanted() {
            beats.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(2));
        }
        Ok(())
    }
}

/// Is a session counting in `beats` right now?
fn is_beating(beats: &AtomicUsize) -> bool {
    let before = beats.load(Ordering::SeqCst);
    wait(|| beats.load(Ordering::SeqCst) > before + 2)
}

/// One test, in order, because the session is one per app (statics).
///
/// Seen red 2026-12-03 with one flag that every session's thread read and wrote, as the single
/// true/false flag this replaced was: "the first session finished closing" (the first call's
/// thread saw the second call's "running" as its own and never stopped, so two sessions held the
/// microphone and the speaker at once). The later steps (a thread that died, the call after it)
/// were not reached in that run.
#[test]
fn each_call_gets_a_working_voice_session_whatever_became_of_the_last_one() {
    // Recorders in other tests wait until no session of this test's is live (BUG-562).
    let _turn = TEST_SESSION_TURN.lock().unwrap_or_else(|held| held.into_inner());
    assert!(!voice_session_running(), "no session before the first call");

    // Call 1: its session runs, and takes a while to close its microphone once stopped.
    let first_closed = Arc::new(AtomicBool::new(false));
    let closed = first_closed.clone();
    let first_opened = Arc::new(AtomicBool::new(false));
    let opened = first_opened.clone();
    assert!(start(move |live| {
        opened.store(true, Ordering::SeqCst);
        while live.wanted() {
            std::thread::sleep(Duration::from_millis(2));
        }
        std::thread::sleep(Duration::from_millis(300)); // closing the microphone and the speaker
        closed.store(true, Ordering::SeqCst);
        Ok(())
    }));
    assert!(voice_session_running());
    assert!(!start(|_| Ok(())), "one session at a time: a second start while one is live does nothing");
    assert!(wait(|| first_opened.load(Ordering::SeqCst)), "the first session's thread is running");
    stop_voice_session();
    assert!(!voice_session_running(), "hanging up ends the session at once");

    // Call 2 starts while call 1's thread is still closing its devices.
    let second = Arc::new(AtomicUsize::new(0));
    assert!(start(beating(second.clone())), "the next call starts a session of its own");
    assert!(!first_closed.load(Ordering::SeqCst), "the first session is still closing (the test's own timing)");
    assert!(wait(|| first_closed.load(Ordering::SeqCst)), "the first session finished closing");
    std::thread::sleep(Duration::from_millis(50));
    assert!(voice_session_running(), "the second call's session is still live after the first one finished closing");
    assert!(is_beating(&second), "and its thread is running: it opened its devices once the first had closed them");
    stop_voice_session();
    assert!(wait(|| !is_beating_now(&second)), "hanging up stops it");

    // Call 3's session dies (a panic in its thread).
    assert!(start(|_| panic!("the voice thread died (this panic is the test's own)")));
    assert!(wait(|| !voice_session_running()), "a session whose thread died is no longer counted as running");
    assert!(voice_session_status().starts_with("Voice failed: "), "and the call bar says the voice failed: {:?}", voice_session_status());

    // Call 4 gets a session all the same.
    let fourth = Arc::new(AtomicUsize::new(0));
    assert!(start(beating(fourth.clone())), "a session whose thread died leaves the next call able to start one");
    assert!(is_beating(&fourth));
    stop_voice_session();
    assert_eq!(voice_session_status(), "", "stopping clears the status line");
    assert!(wait(|| !is_beating_now(&fourth)));
}

/// A VOICE MESSAGE RECORDED IN ANOTHER TEST WAITS WHILE A TEST HOLDS A LIVE SESSION (BUG-562,
/// 2026-12-19): the session test above keeps sessions live for about a second, and a recorder
/// started meanwhile in a voice message test was refused as if a call had the microphone, so the
/// voice message tests failed now and then in a full run. This thread holds the turn and a live
/// session, as that test does; another records, as a voice message test does, and must get its
/// recording once the session is over, not a refusal.
///
/// Seen red 2026-12-19 with the turn left out of `Recorder::start`: "a recording started while
/// a test held a live session was refused: Err(InUse)".
#[test]
fn a_recording_in_a_test_waits_while_a_test_holds_a_live_session() {
    use crate::net::voice_note::{set_stand_in, Recorder, StandIn};
    let turn = TEST_SESSION_TURN.lock().unwrap_or_else(|held| held.into_inner());
    assert!(start(beating(Arc::new(AtomicUsize::new(0)))), "this test's session starts");
    let (asking, asked) = std::sync::mpsc::channel();
    let recorder = std::thread::spawn(move || {
        set_stand_in(Some(StandIn::Sound(vec![0.0; 4_800])));
        let _ = asking.send(());
        Recorder::start("", 24_000, 1_000, 100_000).map(drop)
    });
    asked.recv().expect("the recording thread is about to start");
    std::thread::sleep(Duration::from_millis(200)); // its start has been asked for
    stop_voice_session();
    drop(turn);
    let got = recorder.join().expect("the recording thread ran");
    assert!(got.is_ok(), "a recording started while a test held a live session was refused: {got:?}");
}

/// Did `beats` move in the last few milliseconds?
fn is_beating_now(beats: &AtomicUsize) -> bool {
    let before = beats.load(Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(20));
    beats.load(Ordering::SeqCst) > before
}
