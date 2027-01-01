//! Tests of why the game stopped (crash.rs), on logs as the game writes them.
use super::*;

fn reasons() -> Reasons {
    Reasons::read(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("data/crash_reasons.ron reads")
}

/// A run's log: its first lines, `lines` of ordinary ones, then `end`.
fn log(end: &str) -> String {
    let mut out = String::from(
        "[2026-12-31T02:26:18.100Z INFO  humanity_engine::log_files] ===== HumanityOS v0.1601.0 starting =====\n\
         [2026-12-31T02:26:18.101Z INFO  humanity_engine::log_files] os: windows arch: x86_64\n\
         [2026-12-31T02:26:18.847Z INFO  humanity_engine::renderer::pages_gpu] [Gpu] the pages draw on NVIDIA GeForce RTX 4070 (Dx12, DiscreteGpu) with the Standard limits; the 3D world can be drawn\n\
         [2026-12-31T03:28:23.031Z INFO  humanity_systems::persistence] World saved to C:\\Users\\Ada\\AppData\\Roaming\\HumanityOS\\saves\\servers\\6f7d.json\n",
    );
    for i in 0..60 {
        out.push_str(&format!("[2026-12-31T03:30:{:02}.942Z INFO  humanity_engine::engine::frame_ws_poll] Relay system message: {{\"home\":\"home-1f46\",\"from\":\"Bo Example\"}}\n", i % 20));
    }
    out + end
}

/// What the graphics card's end looked like on 2026-12-30, at 19:30 by the operator's clock.
const CARD_GONE: &str = "[2026-12-31T03:30:24.241Z ERROR wgpu_hal::auxil::dxgi::result] Map buffer failed: The GPU device instance has been suspended. Use GetDeviceRemovedReason to determine the appropriate action. (0x887A0005)\n\
    \n========== PANIC (HumanityOS v0.1601.0) ==========\npanicked at C:\\Users\\Ada\\.cargo\\registry\\src\\index.crates.io-1949cf8c6b5b557f\\egui-wgpu-0.38.0\\src\\renderer.rs:1095:17:\n\
    Failed to create staging buffer for index data. Index count: 35013.\n--- backtrace ---\n   0: dav1d_send_data\n\n============================================\n";

fn panicked(said: &str) -> String {
    format!("\n========== PANIC (HumanityOS v0.1601.0) ==========\npanicked at src\\engine\\doors.rs:88:9:\n{said}\n--- backtrace ---\n   0: hos_program\n\n============================================\n")
}

fn why(end: &str, how: End) -> Option<String> {
    Crash::of(&log(end), how, &reasons(), &[]).map(|c| c.words.why)
}

const PANICKED: End = End::Code(Some(101));

/// EACH KIND OF END HAS ITS OWN WORDS, and one that nobody knows the reason of says so.
#[test]
fn why_it_stopped_is_read_from_its_log() {
    let of = |end: &str, how: End| why(end, how).expect("it stopped unexpectedly");
    assert_eq!(of(CARD_GONE, PANICKED), "why_graphics", "the crash of 2026-12-30");
    assert_eq!(of("[2026-12-31T03:30:24.300Z ERROR humanity_engine] The GPU was lost (the device was removed): saving and closing\n", End::Code(Some(CARD_LOST))), "why_graphics");
    assert_eq!(of("[2026-12-31T03:30:24.300Z ERROR humanity_engine] The GPU was lost (out of video memory: Not enough memory left.): saving and closing\n", End::Code(Some(CARD_LOST))), "why_graphics_memory");
    assert_eq!(of(&panicked("index out of bounds: the len is 3 but the index is 7"), PANICKED), "why_ours");
    assert_eq!(of("", End::Code(Some(-1073741801))), "why_memory");
    // An end nobody planned: an access violation, and nothing said about it.
    for how in [End::Code(Some(-1073741819)), End::Code(None)] {
        assert_eq!(of("", how), "why_unknown", "{how:?}");
    }
    let torn = Crash::of(&log(&panicked("C:\\Games\\HumanityOS\\data\\ship\\homes.ron: expected a comma at 12:4")), PANICKED, &reasons(), &[]).unwrap();
    assert_eq!((torn.words.why.as_str(), torn.file.as_deref()), ("why_file", Some("ship/homes.ron")));
    assert!(torn.why().contains("ship/homes.ron"), "{}", torn.why());
}

/// NO WINDOW for an end that surprises nobody: a game that closed, one that Task Manager or another program ended, a computer that shut
/// down; nor, found at the next start, for a log that just ends. A panic long before the end, on a thread of its own, is no reason for it.
#[test]
fn an_ordinary_end_is_no_crash() {
    let closed = format!("[2026-12-31T03:30:24.300Z INFO  humanity_engine] {CLEAN}\n");
    for (end, how, what) in [
        (closed.as_str(), End::Code(Some(0)), "closed"),
        (closed.as_str(), End::Unseen, "closed, and seen at the next start"),
        ("", End::Code(Some(1)), "another program ended it"),
        ("", End::Code(Some(1073807364)), "Windows was shutting down"),
        ("", End::Unseen, "the power went"),
    ] {
        assert_eq!(why(end, how), None, "{what}");
    }
    let long_ago = panicked("a picture that could not be read") + &log("");
    assert_eq!(why(&long_ago, End::Code(Some(1))), None);
    assert_eq!(why(&long_ago, End::Unseen), None);
    // At the next start a panic at the end of the log tells, and so does the lost card, which closes as it should.
    assert_eq!(why(CARD_GONE, End::Unseen).as_deref(), Some("why_graphics"));
    let lost = format!("[2026-12-31T03:30:24.200Z ERROR humanity_engine] The GPU was lost (gone): saving and closing\n{closed}");
    assert_eq!(why(&lost, End::Unseen).as_deref(), Some("why_graphics"));
}

/// WHAT GOES WITH A REPORT: which version, when, why, where in the code, the graphics card and the log's last forty lines, with no name,
/// address or key in it, and nothing of what an ordinary line says.
#[test]
fn the_text_says_what_a_helper_needs_and_names_nobody() {
    let end = format!(
        "[2026-12-31T03:30:23.000Z WARN  humanity_engine::net] Ada Lovelace could not be reached at 203.0.113.9 over wss://ada.example/ws?token=abcdef0123456789abcdef\n{CARD_GONE}"
    );
    let crash = Crash::of(&log(&end), PANICKED, &reasons(), &["ada lovelace".into(), "x".into()]).unwrap();
    assert_eq!((crash.at.as_str(), crash.saved_at.as_deref()), ("2026-12-31T03:30:24.241Z", Some("2026-12-31T03:28:23.031Z")));
    for has in ["HumanityOS 0.1601.0, windows", "\nStopped: 2026-12-31 03:30:24 UTC\n", "NVIDIA GeForce RTX 4070", "egui-wgpu-0.38.0/src/renderer.rs:1095:17", "Failed to create staging buffer", "Exit code: 101", "0x887A0005", "(you) could not be reached", "engine::frame_ws_poll]"] {
        assert!(crash.text.contains(has), "{has:?} is not in:\n{}", crash.text);
    }
    for none in ["Ada", "Bo Example", "home-1f46", "203.0.113.9", "ada.example", "abcdef0123456789", "Relay system message", "dav1d"] {
        assert!(!crash.text.contains(none), "{none:?} is in:\n{}", crash.text);
    }
    assert!(crash.text.lines().count() < 55);
}

/// Whether the game was in front is the panic hook's line, and is no part of what was said.
#[test]
fn a_game_in_front_says_so() {
    let front = panicked(&format!("a mistake\n{IN_FRONT}"));
    let crash = Crash::of(&log(&front), PANICKED, &reasons(), &[]).unwrap();
    assert!(crash.in_front && crash.text.contains("It said: a mistake\n"), "{}", crash.text);
    assert!(!Crash::of(&log(&panicked("a mistake")), PANICKED, &reasons(), &[]).unwrap().in_front);
}

/// Every word the data file names is there, and the file's own text reads.
#[test]
fn every_reason_has_its_words() {
    let r = reasons();
    for key in r.reasons.iter().flat_map(|r| [&r.why, &r.todo]).chain([&r.ours.why, &r.ours.todo, &r.unknown.why, &r.unknown.todo]) {
        let key = format!("crash.{key}");
        assert!(humanity_core::i18n::has(&key), "no words for {key}");
    }
}
