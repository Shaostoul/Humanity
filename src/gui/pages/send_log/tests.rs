//! "Send my log" beyond the scrubber (scrub_tests.rs): the copy that is made, how much of the log
//! it holds, and when a send is refused. That the bytes go sealed into the direct message under
//! the file's name is chat/attach_send_tests.rs `bytes_for_a_dm_go_sealed_under_their_name`; that
//! the open panel fits a phone is gui/phone_path_tests.rs, scene `send_log_panel`.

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
        r"[2026-12-03T10:22:31.005Z INFO  humanity_engine] log file:  C:\Users\Mariana\AppData\Roaming\HumanityOS\logs\run.log",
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

/// THE COPY: what "Look at it first" shows and Send sends, made from a log with a secret of every
/// kind in it.
#[test]
fn the_copy_holds_no_secret_and_says_what_it_is() {
    let copy = load().expect("the test's own log");
    for s in SECRETS {
        assert!(!copy.text.contains(s), "the copy still holds {s:?}:\n{}", copy.text);
    }
    let first = copy.text.lines().next().unwrap_or("");
    assert!(first.contains(env!("CARGO_PKG_VERSION")) && first.contains("2026-12-03"), "{first}");
    // What a helper reads it for is still there, and a key keeps its first twelve characters.
    assert!(copy.text.contains("call: microphone opened at 48000 Hz"), "{}", copy.text);
    assert!(copy.text.contains("identified as a1b2c3d4e5f6(hidden)"), "{}", copy.text);
    assert_eq!(file_name("2026-12-03"), "run-log-2026-12-03.txt");
}

/// Only the log's end goes, from the start of a line, and the copy says when lines were left out.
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
    let copy = make_copy(&tail, len, cut, "2026-12-03");
    assert!(copy.text.lines().nth(1) == Some(t("send_log.cut_note")), "{}", copy.text);

    // A log shorter than the cap goes whole, with no such line.
    let (all, _, cut) = read_tail(&path, CAP_BYTES).unwrap();
    assert!(!cut && all.starts_with("line 000") && all.lines().count() == 200);
    assert!(!make_copy(&all, len, cut, "2026-12-03").text.contains(t("send_log.cut_note")));
    let _ = std::fs::remove_file(&path);
}

/// Nothing is started when it cannot go, and the panel is told why in words.
#[test]
fn a_send_that_cannot_go_says_why() {
    let mut gs = GuiState::default();
    gs.server_url = "https://chat.example".into();
    assert_eq!(send(&mut gs, "peer", "Ana", "x".into(), "2026-12-03"), Err(t("send_log.not_signed_in").to_string()));
    assert!(gs.clipboard_upload.is_none(), "an upload was started without a sign-in");

    gs.upload_token = Some(("https://chat.example".into(), "tok".into()));
    let (_tx, rx) = std::sync::mpsc::channel();
    gs.clipboard_upload = Some(("general".into(), rx));
    assert_eq!(send(&mut gs, "peer", "Ana", "x".into(), "2026-12-03"), Err(t("send_log.busy").to_string()));
    assert_eq!(gs.chat_active_channel, GuiState::default().chat_active_channel, "the conversation changed though nothing was sent");
}

#[test]
fn a_long_name_is_cut_for_its_button_and_a_nameless_person_shows_a_key_start() {
    assert_eq!(shown_name("  Ana  ", "k"), "Ana");
    let long = shown_name(&"n".repeat(60), "k");
    assert!(long.chars().count() == NAME_CHARS && long.ends_with("..."), "{long}");
    assert_eq!(shown_name("", &"ab".repeat(32)), "abababababab");
}
