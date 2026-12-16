//! The base service's tests (rung 0, and rung 1 piece 1a): the pipe's conversation across versions,
//! who may ask what, the game's line, the pipe check, and both halves of the pipe in one process
//! (the same steps `HumanityOS --base-selftest` runs on Linux in CI).

use super::pipe_server::{converse, Ended, Handler};
use super::*;
use std::io::{self, Read, Write};

/// A scripted connection: what the program sends, and what the base service wrote back.
struct Scripted {
    input: io::Cursor<Vec<u8>>,
    output: Vec<u8>,
}

impl Scripted {
    fn sending(messages: &[ToBase]) -> Scripted {
        let mut input = Vec::new();
        for m in messages {
            pipe::write_frame(&mut input, m).unwrap();
        }
        Scripted { input: io::Cursor::new(input), output: Vec::new() }
    }

    fn answers(&self) -> Vec<FromBase> {
        let mut r = &self.output[..];
        let mut out = Vec::new();
        while let Ok(a) = pipe::read_frame::<_, FromBase>(&mut r) {
            out.push(a);
        }
        out
    }
}

impl Read for Scripted {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.input.read(buf)
    }
}

impl Write for Scripted {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.output.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn pong_handler() -> Handler {
    Arc::new(|request, _peer| match request {
        ToBase::Ping => FromBase::Pong { pid: 1, up_ms: 2 },
        ToBase::Stop => FromBase::Stopping,
        ToBase::Play { .. } => FromBase::Playing { pid: 3, started: false },
        ToBase::Hello { .. } => FromBase::OtherVersion { version: VERSION.into(), pid: 1, game: true },
        other => FromBase::Refused { why: format!("{other:?}") },
    })
}

/// A peer that is this very program (the tests' own process).
const SAME: Peer = Peer { pid: 1, same_program: true };
/// A peer that is another program of this person's (another copy or version of HumanityOS).
const OTHER: Peer = Peer { pid: 2, same_program: false };

/// The hello comes first and must carry this version; then one answer per request, in order.
#[test]
fn a_conversation_opens_with_a_matching_hello() {
    let mut s = Scripted::sending(&[ToBase::Hello { version: VERSION.into() }, ToBase::Ping, ToBase::Ping]);
    assert_eq!(converse(&mut s, VERSION, &pong_handler(), SAME), Ended::Closed, "the program closed the pipe");
    let answers = s.answers();
    assert!(matches!(answers[0], FromBase::Welcome { ref version, .. } if version == VERSION), "{answers:?}");
    assert_eq!(&answers[1..], &[FromBase::Pong { pid: 1, up_ms: 2 }, FromBase::Pong { pid: 1, up_ms: 2 }]);
}

/// Another version (an update replaced the exe under a running base service) gets the base service's
/// version and ONE request of the stable subset, Play, Stop or Ping, and nothing after it; any other
/// request is refused. A conversation that skips the hello is refused too.
#[test]
fn another_version_gets_one_request_of_the_stable_subset() {
    let mut s = Scripted::sending(&[ToBase::Hello { version: "0.0.1".into() }, ToBase::Play { show: Show::Focus }, ToBase::Ping]);
    converse(&mut s, VERSION, &pong_handler(), OTHER);
    let answers = s.answers();
    assert_eq!(answers.len(), 2, "one request across versions, then the end: {answers:?}");
    assert!(matches!(answers[0], FromBase::OtherVersion { game: true, .. }), "{answers:?}");
    assert_eq!(answers[1], FromBase::Playing { pid: 3, started: false });

    for request in [ToBase::Open { page: "chat".into(), show: Show::Focus }, ToBase::SignCheck { nonce: "ab".repeat(32) }, ToBase::GameEvents { pid: 1 }, ToBase::Settings { patch: serde_json::json!({"fov": 70}) }, ToBase::Unlock { show: Show::Focus }, ToBase::Lock] {
        let mut s = Scripted::sending(&[ToBase::Hello { version: "0.0.1".into() }, request.clone(), ToBase::Ping]);
        converse(&mut s, VERSION, &pong_handler(), SAME);
        let answers = s.answers();
        assert_eq!(answers.len(), 2, "{request:?}: {answers:?}");
        assert!(matches!(answers[1], FromBase::Refused { .. }), "{request:?} is not in the stable subset: {answers:?}");
    }

    let mut s = Scripted::sending(&[ToBase::Ping]);
    converse(&mut s, VERSION, &pong_handler(), SAME);
    assert!(matches!(s.answers()[..], [FromBase::Refused { .. }]), "{:?}", s.answers());
}

/// Who may ask what: signing, the game's line and writing the settings only this very program; Play,
/// Stop, Ping, Open, Close, Unlock and Lock any program of this person's (Unlock only shows the unlock
/// window or does what the person's own choice lets the device do; Lock only takes away). Seen red 2026-12-15 with Settings left
/// out of `not_allowed`: the assertion failed on the settings request "from another program".
#[test]
fn only_this_program_may_sign_hold_the_line_or_write_the_settings() {
    for request in [ToBase::SignCheck { nonce: "ab".repeat(32) }, ToBase::GameEvents { pid: 2 }, ToBase::Settings { patch: serde_json::json!({"fov": 70}) }] {
        assert!(matches!(not_allowed(&request, &OTHER), Some(FromBase::Refused { .. })), "{request:?} from another program");
        assert_eq!(not_allowed(&request, &SAME), None, "{request:?} from this program");
    }
    for request in [ToBase::Ping, ToBase::Stop, ToBase::Play { show: Show::Behind }, ToBase::Open { page: "chat".into(), show: Show::Hidden }, ToBase::Close { page: "chat".into() }, ToBase::Unlock { show: Show::Hidden }, ToBase::Lock] {
        assert_eq!(not_allowed(&request, &OTHER), None, "{request:?} is harmless");
    }
}

/// The game's line: only this base service's game gets it; it waits for what the base service asks,
/// in order, and ends when the base service drops the game. Another game asking is named to the event
/// loop (piece 1d: the connections close while it runs), but only when it is the process asking.
#[test]
fn the_game_line_is_the_started_games_alone() {
    let shared: Shared = Arc::new(Mutex::new(GameSlot::default()));
    let game = Peer { pid: 40, same_program: true };
    let named = std::cell::RefCell::new(Vec::new());
    let other = |pid: u32| named.borrow_mut().push(pid);
    // The event loop declines to take it (a game of its own came first, in the meantime).
    let game_events = |pid: u32, peer: &Peer, shared: &Shared| game_events(pid, peer, shared, &other, &|_| false);
    assert!(matches!(game_events(40, &game, &shared), FromBase::Refused { .. }), "not taken");
    assert_eq!(*named.borrow(), vec![40], "a game this base service did not take is named");

    let (tx, rx) = mpsc::channel();
    {
        let mut slot = shared.lock().unwrap();
        slot.pid = Some(40);
        slot.events = Some(Arc::new(Mutex::new(rx)));
    }
    assert!(matches!(game_events(41, &Peer { pid: 41, same_program: true }, &shared), FromBase::Refused { .. }), "another process is not the game");
    assert!(matches!(game_events(40, &Peer { pid: 41, same_program: true }, &shared), FromBase::Refused { .. }), "a process naming the game's pid is not the game");
    assert!(matches!(game_events(77, &Peer { pid: 41, same_program: true }, &shared), FromBase::Refused { .. }), "a process naming another pid is refused");
    assert_eq!(*named.borrow(), vec![40, 41], "only a game that is the process asking is named");

    tx.send(FromBase::Focus).unwrap();
    assert_eq!(game_events(40, &game, &shared), FromBase::Focus);
    drop(tx); // the game ended: the event loop drops its sender
    assert!(matches!(game_events(40, &game, &shared), FromBase::Refused { .. }), "the line ends with the game");
}

/// Piece 1f step 1: a base service with no game takes the first game that asks for the line (one
/// started by `--play`, which started this base service for itself), and only a game that is the
/// process asking; while it has one, another is refused and named, never taken. Seen red on
/// 2026-12-16 with `game_events` refusing every game it did not start, as before this step.
#[test]
fn a_base_service_with_no_game_takes_the_first_that_asks() {
    let shared: Shared = Arc::new(Mutex::new(GameSlot::default()));
    let (tx, rx) = mpsc::channel();
    let rx = Arc::new(Mutex::new(rx));
    let asked = std::cell::RefCell::new(Vec::new());
    let named = std::cell::RefCell::new(Vec::new());
    // What the event loop's adopt_game does to the slot.
    let adopt = |pid: u32| {
        asked.borrow_mut().push(pid);
        let mut slot = shared.lock().unwrap();
        if slot.pid.is_some() {
            return false;
        }
        slot.pid = Some(pid);
        slot.events = Some(rx.clone());
        true
    };
    let other = |pid: u32| named.borrow_mut().push(pid);
    let ask = |pid: u32, by: u32| game_events(pid, &Peer { pid: by, same_program: true }, &shared, &other, &adopt);

    assert!(matches!(ask(50, 51), FromBase::Refused { .. }), "a process naming another's pid is not taken");
    assert!(asked.borrow().is_empty(), "nor offered to the event loop");
    tx.send(FromBase::Focus).unwrap();
    assert_eq!(ask(50, 50), FromBase::Focus, "the first game that asks, as itself, gets the line");
    assert_eq!(*asked.borrow(), vec![50]);
    assert_eq!(shared.lock().unwrap().pid, Some(50));

    assert!(matches!(ask(60, 60), FromBase::Refused { .. }), "a second game is refused while the first runs");
    assert_eq!(*asked.borrow(), vec![50], "and never offered: the slot is taken");
    assert_eq!(*named.borrow(), vec![60], "it is named, so the connections stay closed while it runs");

    tx.send(FromBase::Focus).unwrap();
    assert_eq!(ask(50, 50), FromBase::Focus, "the taken game keeps its line");
}

/// A stop is answered and ends the conversation: nothing after it is read, and the caller is told to
/// stop (once the program has read the answer, the selftest's last step), across versions too. Seen
/// red 2026-12-15 with the cross-version path ending as `Closed`: "a stop across versions".
#[test]
fn a_stop_ends_the_conversation() {
    let mut s = Scripted::sending(&[ToBase::Hello { version: "0.0.1".into() }, ToBase::Stop]);
    assert_eq!(converse(&mut s, VERSION, &pong_handler(), OTHER), Ended::Stop, "a stop across versions");
    let mut s = Scripted::sending(&[ToBase::Hello { version: VERSION.into() }, ToBase::Stop, ToBase::Ping]);
    assert_eq!(converse(&mut s, VERSION, &pong_handler(), SAME), Ended::Stop, "the caller stops");
    let answers = s.answers();
    assert_eq!(answers.len(), 2, "{answers:?}");
    assert_eq!(answers[1], FromBase::Stopping);
}

/// The pipe check: locked signs nothing, a malformed nonce signs nothing, and an unlocked identity's
/// signature verifies for this nonce and no other.
#[test]
fn the_pipe_check_signs_only_what_it_should() {
    let nonce = [7u8; 32];
    assert_eq!(sign_check(&hex::encode(nonce), None), FromBase::Locked);
    let keys = IdentityKeys::generate();
    assert!(matches!(sign_check("XYZ", Some(&keys)), FromBase::Refused { .. }));
    assert!(matches!(sign_check(&"AB".repeat(32), Some(&keys)), FromBase::Refused { .. }), "upper-case hex is not a nonce");

    let FromBase::Signed { base_nonce, public_key, signature } = sign_check(&hex::encode(nonce), Some(&keys)) else {
        panic!("an unlocked identity signs the check");
    };
    assert_eq!(public_key, keys.public_key_hex());
    verify_check(&nonce, &base_nonce, &public_key, &signature).expect("the signature verifies");
    assert!(verify_check(&[8u8; 32], &base_nonce, &public_key, &signature).is_err(), "another program's nonce does not verify");
    let mut bad = hex::decode(&signature).unwrap();
    bad[10] ^= 1;
    assert!(verify_check(&nonce, &base_nonce, &public_key, &hex::encode(bad)).is_err(), "a changed signature does not verify");

    // Each check draws a fresh nonce of its own, so two checks of one nonce sign different bytes.
    let FromBase::Signed { base_nonce: again, .. } = sign_check(&hex::encode(nonce), Some(&keys)) else { panic!() };
    assert_ne!(base_nonce, again);
}

/// Both halves of the real pipe in this process: the claim and the refused second claim, the
/// version check, a ping, the pipe check verified, a refused page and a stop.
/// THE RULE FOR THE CONNECTIONS (piece 1d): they run only with the identity unlocked and no game
/// running, and then only while Stay connected is on or a Chat window is open.
///
/// Seen red 2026-12-15 with the game left out of the rule: "the connections ran beside a game".
#[test]
fn the_connections_run_unlocked_with_no_game_when_wanted() {
    assert!(links_wanted(true, false, true, false), "Stay connected on, no window");
    assert!(links_wanted(true, false, false, true), "a Chat window open, Stay connected off");
    assert!(!links_wanted(true, false, false, false), "neither: nothing to keep them for");
    assert!(!links_wanted(true, true, true, true), "the connections ran beside a game");
    assert!(!links_wanted(false, false, true, true), "locked: nothing to connect with");
}

/// The notification settings after a settings change (piece 1e, which took over from piece 1d's Stay
/// connected alone): untouched by a change that does not name them; each field a change names taken
/// (Stay connected, the background switch, the tray's Mute everything and its Unmute), the rest kept;
/// and a change that removes them leaves the defaults, as config.json's own reading does.
#[test]
fn a_settings_change_reaches_the_notification_settings() {
    use crate::notifications::LocalSettings;
    let now = LocalSettings { tray: false, ..LocalSettings::default() };
    assert!(notifications_after(&now, &serde_json::json!({"font_size": 18})).is_none(), "not about notifications");
    let after = notifications_after(&now, &serde_json::json!({"notifications": {"stay_connected": true, "background": true}})).unwrap();
    assert!(after.stay_connected && after.background && !after.tray, "the named fields taken, the rest kept");
    let muted = notifications_after(&now, &serde_json::json!({"notifications": {"mutes": {"everything": 0}}})).unwrap();
    assert_eq!(muted.mutes.everything, Some(0), "the tray's Mute everything");
    let back = notifications_after(&muted, &serde_json::json!({"notifications": {"mutes": {"everything": null}}})).unwrap();
    assert_eq!(back.mutes.everything, None, "Unmute");
    let gone = notifications_after(&after, &serde_json::json!({"notifications": null})).unwrap();
    assert_eq!(gone, LocalSettings::default(), "removed: the defaults");
}

/// The tray's Open the crash log opens the log that says why the game stopped (piece 1e, step 4):
/// game-crash.log when this run added to it (a panic), else the run's game.log (a crash no panic
/// caught), and game.log when there is no crash record at all. Seen red 2026-12-15 with `crash_log`
/// always naming game-crash.log: "an old crash record is not this run's", left game-crash.log, right
/// game.log.
#[test]
fn a_crash_log_is_this_runs_when_written_since_it_started() {
    let dir = humanity_core::test_temp::dir("base-crash-log");
    let (run, crash) = (dir.join(crate::log_files::RUN), dir.join(crate::log_files::CRASH));
    std::fs::write(&run, "the run").unwrap();
    assert_eq!(crash_log(&dir, std::time::SystemTime::now()), run, "no crash record at all: the run's log");
    std::fs::write(&crash, "an old panic").unwrap();
    let later = std::time::SystemTime::now() + Duration::from_secs(60);
    assert_eq!(crash_log(&dir, later), run, "an old crash record is not this run's");
    let earlier = std::time::SystemTime::now() - Duration::from_secs(60);
    assert_eq!(crash_log(&dir, earlier), crash, "a crash record written since the game started");
}

#[test]
fn the_selftest_passes() {
    let steps = selftest_steps().unwrap_or_else(|e| panic!("the base selftest failed: {e}"));
    assert!(steps.len() >= 9, "{steps:?}");
}
