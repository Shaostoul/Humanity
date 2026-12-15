//! "Send my log" beyond the scrubber (scrub_tests.rs): the copy that is made, which logs it holds and
//! how much of each, and when a send is refused. That the bytes go sealed into the direct message
//! under the file's name is chat/attach_send_tests.rs `bytes_for_a_dm_go_sealed_under_their_name`;
//! that the open panel fits a phone is gui/phone_path_tests.rs, scene `send_log_panel`; that a
//! start keeps the run before it is log_files.rs `a_start_keeps_the_last_run_and_only_the_last`.
//!
//! Every log here is written into a scratch folder of its own (`humanity_core::test_temp`), deleted
//! when the test ends: a test never reads or writes the logs of whoever runs it.
//!
//! RED FIRST (2026-12-05). Run against the code before the run before this one and the crash record
//! could be sent (`copy_from` reading game.log alone, the way the old `load` did, and a start that
//! emptied game.log), 6 of the 24 tests then in this filter failed:
//!   log_files.rs a_start_keeps_the_last_run_and_only_the_last: "game.prev.log: The system cannot
//!     find the file specified. (the folder holds ["game.log"])"
//!   the_crash_record_is_scrubbed_like_the_rest: "There is no log to send" (game-crash.log never read)
//!   every_chosen_part_goes_under_its_own_line and the_panel_opens_with_every_log_there_is_chosen:
//!     the copy's parts were [] where [ThisRun, LastRun, Crashes] was wanted
//!   the_copy_stays_under_the_cap: "the copy is 262339 bytes, over the cap of 262144" (the old copy
//!     put its first line and the scrubber's longer placeholders on top of a full 256 KB)
//!   a_short_part_leaves_its_room_to_the_others: only one part in the copy.
//! The rest passed then too: the ones about the scrubber, the tail, the send and `share` alone.

use super::*;

/// One secret of each kind the scrubber knows, as SECRETS lists them.
const SECRETS: [&str; 8] = [
    "tok-9f8e7d6c",
    "correct horse",
    "c0ffee11223344556677",
    "203.0.113.77",
    "Mariana",
    "absorb abstract",
    "RWeJCrze8SNFZ4",
    "hunter2",
];

/// A log as the app writes one, with every one of `SECRETS` in it.
pub(super) fn sample_log() -> String {
    [
        "[2026-12-03T10:22:31.004Z INFO  humanity_engine] ===== HumanityOS v0.1587.0 starting =====",
        r"[2026-12-03T10:22:31.005Z INFO  humanity_engine] log file:  C:\Users\Mariana\AppData\Roaming\HumanityOS\logs\game.log",
        "[2026-12-03T10:22:33.120Z WARN  humanity_engine::gui] upload failed: https://chat.example/api/upload?token=tok-9f8e7d6c&encrypted=1: timed out",
        "[2026-12-03T10:22:34.000Z INFO  humanity_engine::net] identified as a1b2c3d4e5f6c0ffee11223344556677a1b2c3d4e5f6c0ffee11223344556677",
        "[2026-12-03T10:22:35.500Z INFO  humanity_engine::net::webrtc] ICE candidate 203.0.113.77:54021 typ srflx",
        "[2026-12-03T10:22:36.000Z WARN  humanity_engine::config] unlock failed, passphrase: correct horse battery staple",
        "[2026-12-03T10:22:37.000Z WARN  humanity_engine::net] restore typed: abandon ability able about above absent absorb abstract absurd abuse access accident",
        "[2026-12-03T10:22:38.000Z INFO  humanity_engine::net] sig q83vEjRWeJCrze8SNFZ4kKvN7wEjRWeJq83vEjRWeJA= ok, secret=hunter2",
        "[2026-12-03T10:22:39.000Z INFO  humanity_engine::net::voice] call: microphone opened at 48000 Hz",
    ]
    .join("\n")
}

/// A crash as the panic hook writes one (log_files.rs `init_now`), with the person's folder, an
/// address and a server token in it.
fn sample_crash() -> String {
    [
        "",
        "========== PANIC (HumanityOS v0.1587.0) ==========",
        r"panicked at src\net\voice.rs:812:9: opened C:\Users\Mariana\AppData\Roaming\HumanityOS\calls.json",
        "peer 198.51.100.23:3478 refused the call, header Bearer eyJhbGciOi.crashpayload.sig",
        "--- backtrace ---",
        "   0: humanity_engine::net::voice::open_call",
        "             at /home/mariana/src/humanity/src/net/voice.rs:812",
        "============================================",
    ]
    .join("\n")
}

/// A scratch folder of logs as the app leaves them: this run, the run before (which ended in the
/// crash), and the crash record. The panel reads these in a test build (`with_logs`).
pub(super) fn sample_logs() -> humanity_core::test_temp::TempPath {
    let dir = humanity_core::test_temp::dir("send_log_sample");
    std::fs::write(dir.join(log_files::RUN), sample_log()).unwrap();
    std::fs::write(dir.join(log_files::PREVIOUS), format!("{}{}\n", sample_log(), sample_crash())).unwrap();
    std::fs::write(dir.join(log_files::CRASH), sample_crash()).unwrap();
    dir
}

/// Each part's own line and the text after it (its empty lines left out), in the order the copy
/// holds them.
fn sections(copy: &Copy) -> Vec<(Part, String)> {
    let mut out: Vec<(Part, String)> = Vec::new();
    for line in copy.text.lines().filter(|l| !l.is_empty()) {
        if let Some(part) = Part::ALL.into_iter().find(|p| line == p.section()) {
            out.push((part, String::new()));
        } else if let Some((_, body)) = out.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    out
}

const ALL: [bool; PARTS] = [true; PARTS];

/// THE COPY: what "Look at it first" shows and Send sends, made from logs with a secret of every
/// kind in each of them.
#[test]
fn the_copy_holds_no_secret_and_says_what_it_is() {
    let dir = sample_logs();
    let copy = copy_from(&dir, ALL, "2026-12-03").expect("the test's own logs");
    for s in SECRETS {
        assert!(!copy.text.contains(s), "the copy still holds {s:?}:\n{}", copy.text);
    }
    let first = copy.text.lines().next().unwrap_or("");
    assert!(first.contains(env!("CARGO_PKG_VERSION")) && first.contains("2026-12-03"), "{first}");
    // What a helper reads it for is still there, and a key keeps its first twelve characters.
    assert!(copy.text.contains("call: microphone opened at 48000 Hz"), "{}", copy.text);
    assert!(copy.text.contains("identified as a1b2c3d4e5f6(hidden)"), "{}", copy.text);
    assert_eq!(file_name("2026-12-03"), "humanityos-logs-2026-12-03.txt");
}

/// The panel the phone sweep and a person see: opened on the logs there are, every one of them
/// chosen, and the copy made from them (in a test build, the scratch logs of `sample_logs`).
#[test]
fn the_panel_opens_with_every_log_there_is_chosen() {
    let p = opened();
    assert_eq!(p.chosen, ALL);
    let copy = p.copy.expect("made when the panel opens").expect("the sample logs");
    assert_eq!(sections(&copy).iter().map(|(part, _)| *part).collect::<Vec<_>>(), Part::ALL);
    assert!(p.sizes.iter().all(|n| *n > 0), "{:?}", p.sizes);
}

/// The parts chosen when the panel opens are the ones on this device: an empty crash record, or no
/// run before this one (the first start), is not offered as though it held something.
#[test]
fn what_is_chosen_at_first_is_what_is_there() {
    let dir = humanity_core::test_temp::dir("send_log_first_start");
    std::fs::write(dir.join(log_files::RUN), "this run\n").unwrap();
    assert_eq!(chosen_at_first(sizes_in(&dir)), [true, false, false], "a first start offered a run before it");
    std::fs::write(dir.join(log_files::CRASH), "").unwrap();
    std::fs::write(dir.join(log_files::PREVIOUS), "the run that crashed\n").unwrap();
    assert_eq!(chosen_at_first(sizes_in(&dir)), [true, true, false], "an empty crash record was chosen");
}

/// Each chosen part goes, under a line naming it and its file, in the panel's order, whole when it
/// is short; a part not chosen does not go at all; with nothing chosen there is no copy.
#[test]
fn every_chosen_part_goes_under_its_own_line() {
    let dir = humanity_core::test_temp::dir("send_log_parts");
    let words = [(Part::ThisRun, "this run: the call opened\n"), (Part::LastRun, "the run before: the call froze\n"), (Part::Crashes, "a crash: index out of bounds\n")];
    for (part, line) in words {
        std::fs::write(dir.join(part.file()), line).unwrap();
    }

    let copy = copy_from(&dir, ALL, "2026-12-05").expect("three logs");
    let got = sections(&copy);
    assert_eq!(got.iter().map(|(p, _)| *p).collect::<Vec<_>>(), Part::ALL, "the parts and their order:\n{}", copy.text);
    for ((part, body), (_, line)) in got.iter().zip(words) {
        assert!(body.contains(line), "{part:?} does not hold its log:\n{}", copy.text);
        assert!(part.section().contains(part.file()), "{part:?}'s line does not name its file");
    }
    for (s, (part, line)) in copy.parts.iter().zip(words) {
        assert_eq!((s.part, s.len, s.cut), (part, line.len() as u64, false), "{s:?}");
    }

    let copy = copy_from(&dir, [true, false, true], "2026-12-05").expect("two logs");
    assert_eq!(sections(&copy).iter().map(|(p, _)| *p).collect::<Vec<_>>(), [Part::ThisRun, Part::Crashes], "{}", copy.text);
    assert!(!copy.text.contains("the call froze"), "a part not chosen went:\n{}", copy.text);

    assert_eq!(copy_from(&dir, [false; PARTS], "2026-12-05"), Err(t("send_log.nothing_chosen").to_string()));
}

/// The crash record goes through the same scrubber as the run's log: the person's folder, an
/// internet address and a server token written by a panic come out.
#[test]
fn the_crash_record_is_scrubbed_like_the_rest() {
    let dir = humanity_core::test_temp::dir("send_log_crash");
    std::fs::write(dir.join(log_files::CRASH), sample_crash()).unwrap();
    let copy = copy_from(&dir, [false, false, true], "2026-12-05").expect("the crash record alone");
    let body = &sections(&copy)[0].1;
    assert!(body.contains("PANIC (HumanityOS") && body.contains("open_call"), "the crash is not in the copy:\n{}", copy.text);
    for leak in ["Mariana", "mariana", "198.51.100.23", "eyJhbGciOi", "crashpayload"] {
        assert!(!copy.text.contains(leak), "the crash record still holds {leak:?}:\n{}", copy.text);
    }
    assert!(body.contains(r"C:\Users\(you)\AppData") && body.contains("(ip address):3478") && body.contains("Bearer (hidden)"), "{body}");
}

/// However long the logs are, the copy is at most `CAP_BYTES`, every part's end is there from the
/// start of a line under a cut note, and the crash record keeps to its own most. The crash record
/// here is all internet addresses, each of which the scrubber writes LONGER than it was.
#[test]
fn the_copy_stays_under_the_cap() {
    let dir = humanity_core::test_temp::dir("send_log_cap");
    let lines = |what: &str| (0..20_000).map(|i| format!("{what} line {i:06} of a long log\n")).collect::<String>();
    std::fs::write(dir.join(log_files::RUN), lines("this run")).unwrap();
    std::fs::write(dir.join(log_files::PREVIOUS), lines("last run")).unwrap();
    let addresses: String = (0..40_000).map(|i| format!("peer 10.{}.{}.1 1.2.3.4 5.6.7.8\n", i / 250 % 250, i % 250)).collect();
    std::fs::write(dir.join(log_files::CRASH), addresses).unwrap();

    let copy = copy_from(&dir, ALL, "2026-12-05").expect("three long logs");
    assert!(copy.text.len() as u64 <= CAP_BYTES, "the copy is {} bytes, over the cap of {CAP_BYTES}", copy.text.len());
    let got = sections(&copy);
    assert_eq!(got.iter().map(|(p, _)| *p).collect::<Vec<_>>(), Part::ALL, "a part is missing");
    for (part, body) in &got {
        let mut body_lines = body.lines();
        assert_eq!(body_lines.next(), Some(t("send_log.cut_note")), "{part:?} was cut without saying so");
        let want = match part {
            Part::ThisRun => "this run line ",
            Part::LastRun => "last run line ",
            Part::Crashes => "peer (ip address) (ip address) (ip address)",
        };
        assert!(body_lines.all(|l| l.starts_with(want)), "{part:?} holds a cut line:\n{body}");
    }
    let crash = copy.parts.iter().find(|s| s.part == Part::Crashes).unwrap();
    assert!(crash.cut && crash.sent <= CRASH_CAP, "{crash:?}");
    // The run logs share what the crash record leaves, and the last lines of each are there.
    assert!(copy.text.contains("this run line 019999") && copy.text.contains("last run line 019999"));
}

/// A short part keeps all of itself and leaves its share of the room to the others.
#[test]
fn a_short_part_leaves_its_room_to_the_others() {
    assert_eq!(share(&[10, 1000, 1000], 300), [10, 145, 145]);
    assert_eq!(share(&[50, 60], 300), [50, 60]);
    assert_eq!(share(&[], 300), Vec::<u64>::new());

    let dir = humanity_core::test_temp::dir("send_log_share");
    let long: String = (0..20_000).map(|i| format!("this run line {i:06} of a long log\n")).collect();
    std::fs::write(dir.join(log_files::RUN), long).unwrap();
    std::fs::write(dir.join(log_files::PREVIOUS), "a short run before\n").unwrap();
    let copy = copy_from(&dir, [true, true, false], "2026-12-05").expect("two logs");
    let this = copy.parts[0];
    assert!(this.cut && this.sent > CAP_BYTES * 9 / 10, "this run's log got {} of {CAP_BYTES}", this.sent);
    assert!(!copy.parts[1].cut, "{:?}", copy.parts[1]);
}

/// Only the log's end is read, from the start of a line.
#[test]
fn only_the_end_of_a_long_log_is_read() {
    let path = humanity_core::test_temp::file("send_log_tail", "log");
    let lines: Vec<String> = (0..200).map(|i| format!("line {i:03} of the log")).collect();
    std::fs::write(&path, lines.join("\n")).unwrap();
    let whole = std::fs::metadata(&path).unwrap().len();

    let (tail, len, cut) = read_tail(&path, 100).unwrap();
    assert!((len, cut) == (whole, true), "{len} {cut}");
    assert!(tail.len() <= 100 && tail.starts_with("line 1") && tail.ends_with("line 199 of the log"), "{tail:?}");
    assert!(tail.lines().all(|l| l.len() == "line 000 of the log".len()), "a cut line was kept: {tail:?}");

    // A log shorter than the cap is read whole.
    let (all, _, cut) = read_tail(&path, CAP_BYTES).unwrap();
    assert!(!cut && all.starts_with("line 000") && all.lines().count() == 200);
}

/// Nothing is started when it cannot go, and the panel is told why in words.
#[test]
fn a_send_that_cannot_go_says_why() {
    let mut gs = GuiState::default();
    gs.servers.server_url = "https://chat.example".into();
    assert_eq!(send(&mut gs, "peer", "Ana", "x".into(), "2026-12-03"), Err(t("send_log.not_signed_in").to_string()));
    assert!(gs.chat.clipboard_upload.is_none(), "an upload was started without a sign-in");

    gs.chat.upload_token = Some(("https://chat.example".into(), "tok".into()));
    let (_tx, rx) = std::sync::mpsc::channel();
    gs.chat.clipboard_upload = Some(("general".into(), rx));
    assert_eq!(send(&mut gs, "peer", "Ana", "x".into(), "2026-12-03"), Err(t("send_log.busy").to_string()));
    assert_eq!(gs.chat.chat_active_channel, GuiState::default().chat.chat_active_channel, "the conversation changed though nothing was sent");
}

#[test]
fn a_long_name_is_cut_for_its_button_and_a_nameless_person_shows_a_key_start() {
    assert_eq!(shown_name("  Ana  ", "k"), "Ana");
    let long = shown_name(&"n".repeat(60), "k");
    assert!(long.chars().count() == NAME_CHARS && long.ends_with("..."), "{long}");
    assert_eq!(shown_name("", &"ab".repeat(32)), "abababababab");
}
