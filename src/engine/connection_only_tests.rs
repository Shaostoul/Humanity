// The connection without a window (engine/connection_only.rs, BUG-462), booted for real with no
// GPU on the repo's data, saves in a scratch folder, and settings in the test program's stand-in
// folder (humanity_core::storage::os_root in a test build): never the person's own.

use super::*;
use std::sync::mpsc;

fn scratch_saves(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("humanityos-connection-only-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch saves folder");
    dir
}

fn data_dir() -> PathBuf {
    PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// A config whose identity opens without the person (a plaintext key, the legacy form the config
/// still loads) and that never dials anything: the first run is not done, so `may_auto_connect`
/// says no and the run only ticks.
fn open_but_quiet() -> crate::config::AppConfig {
    crate::config::AppConfig { private_key_hex: "11".repeat(32), completed_onboarding: false, ..Default::default() }
}

/// An identity that does not open without the person (a fresh install has none at all) ends the
/// run by itself, saying so, so the phone's caller takes its "staying connected" notification
/// down instead of holding it over a connection that cannot exist.
///
/// Seen red 2026-12-04 with `may_run` answering true whatever the identity: the run ticked on and
/// "a locked identity ends the run, said as Locked" timed out.
#[test]
fn a_locked_identity_ends_the_run_and_says_so() {
    let runner = Runner::new();
    let saves = scratch_saves("locked");
    let (tx, rx) = mpsc::channel();
    let started = runner.start(Start {
        data_dir: data_dir(),
        saves_dir: saves.clone(),
        config: None,
        on_end: Box::new(move |why| {
            let _ = tx.send(why);
        }),
    });
    assert!(started, "the first run starts");
    let why = rx.recv_timeout(Duration::from_secs(120)).expect("a locked identity ends the run, said as Locked");
    assert_eq!(why, Ended::Locked);
    runner.hand_over();
    let _ = std::fs::remove_dir_all(&saves);
}

/// The window takes over (src/android.rs, before the windowed app boots): a run going stops and
/// is joined before `hand_over` returns, its end is not reported (the window owns the service
/// now), and no run starts after it in the process.
///
/// Seen red 2026-12-04 with `hand_over` not setting `window`: "no run starts once the window took
/// over".
#[test]
fn the_window_takes_over_and_no_run_starts_after() {
    let runner = Runner::new();
    let saves = scratch_saves("hand-over");
    let (tx, rx) = mpsc::channel();
    assert!(runner.start(Start {
        data_dir: data_dir(),
        saves_dir: saves.clone(),
        config: Some(open_but_quiet()),
        on_end: Box::new(move |why| {
            let _ = tx.send(why);
        }),
    }));
    assert!(
        !runner.start(Start { data_dir: data_dir(), saves_dir: saves.clone(), config: None, on_end: Box::new(|_| {}) }),
        "one run at a time"
    );
    // Long enough for the boot to finish and the loop to tick, so the stop meets a running loop.
    std::thread::sleep(Duration::from_secs(3));
    let asked = Instant::now();
    runner.hand_over();
    assert!(!runner.running(), "the run is over when hand_over returns");
    assert!(asked.elapsed() < Duration::from_secs(60), "the hand-over waited {:?}", asked.elapsed());
    assert!(rx.try_recv().is_err(), "a run stopped by the window reports no end of its own");
    assert!(
        !runner.start(Start { data_dir: data_dir(), saves_dir: saves.clone(), config: None, on_end: Box::new(|_| {}) }),
        "no run starts once the window took over"
    );
    let _ = std::fs::remove_dir_all(&saves);
}

/// Which settings reconnect by themselves after a phone restart or an update (src/android.rs,
/// BUG-462): Stay connected on AND an identity that opens without the person. Always ask and Quick
/// PIN need the person, so nothing starts and the service's notification never flashes up over a
/// connection that cannot open; Stay connected off starts nothing at all.
///
/// Seen red 2026-12-04 with `reconnects_alone` answering the switch alone: "Always ask needs the
/// person: no reconnect".
#[test]
fn only_an_identity_that_opens_alone_reconnects_after_a_restart() {
    use crate::config::AppConfig;
    use humanity_core::auto_unlock::AutoUnlockMode;
    let sealed = |mode| {
        let mut c = AppConfig { encrypted_private_key: "ab".into(), public_key_hex: "cd".into(), auto_unlock_mode: mode, ..Default::default() };
        c.notifications.stay_connected = true;
        c
    };
    assert!(reconnects_alone(&sealed(AutoUnlockMode::Keychain)), "Remember on this device reconnects by itself");
    assert!(!reconnects_alone(&sealed(AutoUnlockMode::AlwaysPrompt)), "Always ask needs the person: no reconnect");
    assert!(!reconnects_alone(&sealed(AutoUnlockMode::KeychainPin)), "Quick PIN needs the person: no reconnect");
    let mut off = sealed(AutoUnlockMode::Keychain);
    off.notifications.stay_connected = false;
    assert!(!reconnects_alone(&off), "Stay connected off: nothing at a restart");
    let mut unnamed = sealed(AutoUnlockMode::Keychain);
    unnamed.public_key_hex.clear();
    assert!(!reconnects_alone(&unnamed), "the boot skips a silent unlock without the public key, so no reconnect");
    let mut fresh = AppConfig::default();
    fresh.notifications.stay_connected = true;
    assert!(!reconnects_alone(&fresh), "no identity at all: nothing to connect with");
    let mut clear = open_but_quiet();
    clear.notifications.stay_connected = true;
    assert!(reconnects_alone(&clear), "a key kept in the clear opens by itself");
}
