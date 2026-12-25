//! Tests of the trial run (trial.rs), with small commands of the system's own standing in for the new
//! program: it answers, answers as another, ends badly, never ends, or cannot start.

use super::*;

/// The system's shell running `script` (`windows` on Windows).
fn shell(unix: &str, windows: &str) -> Command {
    if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.args(["/d", "/c", windows]);
        c
    } else {
        let mut c = Command::new("sh");
        c.args(["-c", unix]);
        c
    }
}

const LONG: Duration = Duration::from_secs(30);

/// A program that says it is the version asked for, and ends well, runs here.
#[test]
fn a_program_that_answers_runs_here() {
    assert_eq!(run(shell("echo 'HumanityOS 0.1600.9 runs here'", "echo HumanityOS 0.1600.9 runs here"), "v0.1600.9", LONG), Ok(()));
    assert_eq!(answer(), format!("HumanityOS {} runs here", env!("CARGO_PKG_VERSION")), "what this version says of itself");
}

/// Another version's answer, a bad end (with the right answer too) and no answer are each refused, and say why.
#[test]
fn every_other_end_is_refused_and_says_why() {
    let other = run(shell("echo 'HumanityOS 0.1600.8 runs here'", "echo HumanityOS 0.1600.8 runs here"), "v0.1600.9", LONG).unwrap_err();
    assert!(other.contains("0.1600.8"), "{other}");
    let bad = run(shell("echo 'HumanityOS 0.1600.9 runs here'; exit 7", "echo HumanityOS 0.1600.9 runs here& exit 7"), "v0.1600.9", LONG).unwrap_err();
    assert!(bad.contains('7'), "{bad}");
    assert!(run(shell("true", "rem"), "v0.1600.9", LONG).is_err(), "a program that said nothing");
}

/// One that never ends is stopped at the limit.
#[test]
fn a_program_that_never_ends_is_stopped_at_the_limit() {
    let begun = Instant::now();
    let got = run(shell("exec sleep 60", "ping -n 60 127.0.0.1"), "v0.1600.9", Duration::from_secs(1)).unwrap_err();
    assert!(begun.elapsed() < Duration::from_secs(30), "it was waited for: {:?}", begun.elapsed());
    assert!(got.contains('1'), "{got}");
}

/// A file the system cannot start at all: not a program, or not there.
#[test]
fn a_file_that_is_no_program_does_not_run() {
    let dir = humanity_core::test_temp::dir("trial_no_program");
    let file = dir.path().join("HumanityOS.exe.update-0.1600.9.part");
    assert!(trial(&file, None, "v0.1600.9").is_err(), "a file that is not there ran");
    std::fs::write(&file, vec![7u8; 100_000]).unwrap();
    assert!(trial(&file, None, "v0.1600.9").is_err(), "bytes that are no program ran");
}

/// The name the download has (`….part`) does not keep a real program from starting: the system's own `whoami`
/// (a shell elsewhere) under such a name starts, and is refused only because it does not know the flag.
#[test]
fn a_program_under_the_downloads_name_starts() {
    let dir = humanity_core::test_temp::dir("trial_part_name");
    let file = dir.path().join("HumanityOS.exe.update-0.1600.9.part");
    let real = if cfg!(windows) { "C:/Windows/System32/whoami.exe" } else { "/bin/sh" };
    std::fs::copy(real, &file).unwrap();
    let got = trial(&file, None, "v0.1600.9").unwrap_err();
    // Both end with a code of their own for a flag they do not know: whoami 1, dash and bash 2.
    let ended = humanity_core::i18n::tf("app_update.why.trial_ended", &[("how", if cfg!(windows) { &1 } else { &2 })]);
    assert_eq!(got, ended, "it did not start");
}
