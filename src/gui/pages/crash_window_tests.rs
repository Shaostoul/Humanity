//! Tests of the window that says why the game stopped (crash.rs). What it says is read from the log: src/crash_tests.rs.
use super::*;
use humanity_core::test_temp;

const STOPPED: &str = "[2026-12-31T02:26:18.100Z INFO  humanity_engine::log_files] ===== HumanityOS v0.1601.0 starting =====\n\
    [2026-12-31T03:28:23.031Z INFO  humanity_systems::persistence] World saved to C:\\saves\\a.json\n\
    \n========== PANIC (HumanityOS v0.1601.0) ==========\npanicked at src\\engine\\doors.rs:88:9:\nindex out of bounds\n--- backtrace ---\n   0: x\n";

fn close() {
    OPEN.with(|o| *o.borrow_mut() = None);
}

fn shown() -> Option<(bool, String)> {
    with(|w| (w.kept, w.report.crash.at.clone()))
}

/// The words the base service's window shows, drawn as it draws them.
fn words(ctx: &egui::Context, state: &mut GuiState) -> Vec<egui::epaint::ClippedShape> {
    let theme = crate::gui::theme::load_theme();
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(660.0, 560.0))), ..Default::default() };
    let _ = ctx.run_pass(input(), |ctx| draw_window(ctx, &theme, state));
    ctx.run_pass(input(), |ctx| draw_window(ctx, &theme, state)).shapes
}

fn says(shapes: &[egui::epaint::ClippedShape], words: &str) -> bool {
    crate::gui::screen_surface::find_text_in_shapes(shapes, words).is_some()
}

/// AT THE NEXT START the game says it where nobody had: once, and not where the base service's window had said it, or after a good end.
#[test]
fn the_next_start_says_why_the_last_one_stopped_once() {
    let (logs, home) = (test_temp::dir("crash_logs"), test_temp::dir("crash_home"));
    let state = GuiState::default();
    let previous = logs.join(crate::log_files::PREVIOUS);
    std::fs::write(&previous, format!("{STOPPED}[2026-12-31T03:30:00.000Z INFO  humanity_engine] {}\n", crate::crash::CLEAN)).unwrap();
    close();
    look_back(&state, &logs, &home);
    assert_eq!(shown(), None, "the last run ended well");

    std::fs::write(&previous, STOPPED).unwrap();
    look_back(&state, &logs, &home);
    assert_eq!(shown(), Some((false, "2026-12-31T03:28:23.031Z".to_string())));
    close();
    look_back(&state, &logs, &home);
    assert_eq!(shown(), None, "it was said before");
}

/// A REPORT THAT COULD NOT BE SENT is kept and offered at the next start, with what the person wrote; one that was sent is not.
#[test]
fn a_report_waits_for_a_connection() {
    let (logs, home) = (test_temp::dir("crash_logs"), test_temp::dir("crash_home"));
    let state = GuiState::default();
    std::fs::write(logs.join(crate::log_files::PREVIOUS), STOPPED).unwrap();
    close();
    look_back(&state, &logs, &home);
    with(|w| {
        w.report.doing = "opening a door".into();
    });
    assert!(unsent(), "an update does not install itself over words nobody has yet");
    with(|w| settle(w, Err("no connection".into()), &home));
    assert!(!unsent(), "they are kept");
    close();
    look_back(&state, &logs, &home);
    assert_eq!(shown().map(|(kept, _)| kept), Some(true));
    with(|w| {
        assert!(text_of(&w.report).contains("opening a door") && w.writing);
        settle(w, Ok(7), &home);
    });
    close();
    look_back(&state, &logs, &home);
    assert_eq!(shown(), None);
}

/// THE WINDOW: why, what to do, when it was saved and the buttons. The whole text is on it before anything can be sent, and the text that is
/// sent is never more than the server takes.
#[test]
fn the_window_says_why_and_shows_what_would_be_sent() {
    let reasons = Reasons::read(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).unwrap();
    let crash = Crash::of(STOPPED, End::Code(Some(101)), &reasons, &[]).unwrap();
    let (ctx, mut state) = (crate::gui::headless::context(), GuiState::default());
    open(crash.clone(), 1, true);
    let first = words(&ctx, &mut state);
    for key in ["crash.title", "crash.why_ours", "crash.do_ours", "crash.start_again", "crash.send_feedback", "crash.copy", "crash.close"] {
        assert!(says(&first, humanity_core::i18n::t_dyn(key)), "{key} is not on the window");
    }
    for key in ["crash.who_sees", "base.tray_play_simplest", "base.tray_go_back"] {
        assert!(!says(&first, humanity_core::i18n::t_dyn(key)), "{key} is on it already");
    }
    with(|w| w.writing = true);
    let second = words(&ctx, &mut state);
    assert!(says(&second, t("crash.who_sees")) && says(&second, "doors.rs:88:9"), "what would be sent is not shown");
    // This log does not say which system it was on.
    assert!(crash.text.starts_with("HumanityOS 0.1601.0\nStopped: 2026-12-31 03:28:23 UTC\n"), "{}", crash.text);

    open(crash.clone(), 2, true);
    let twice = words(&ctx, &mut state);
    assert!(says(&twice, t("base.tray_play_simplest")) && says(&twice, t("base.tray_go_back")));

    let mut long = Report { crash, doing: "ü".repeat(1_000) };
    long.crash.text = "é".repeat(MOST_BYTES);
    assert!(text_of(&long).len() <= MOST_BYTES);
    close();
}

/// What the window looks like, at the size the base service opens it: for a mistake of ours the second time in a row, for a lost graphics card,
/// for an end nobody can explain, and with the text before it is sent.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots`"]
fn snapshot_crash_window() {
    let reasons = Reasons::read(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).unwrap();
    let begun = STOPPED.split("\n\n").next().unwrap();
    let card = format!("{begun}\n[2026-12-31T03:30:24.300Z ERROR humanity_engine] The GPU was lost (the device was removed): saving and closing\n");
    let silent = format!("{begun}\n");
    for (name, log, code, times, writing) in [
        ("crash_window_ours", STOPPED, 101, 2, false),
        ("crash_window_card", card.as_str(), crate::crash::CARD_LOST, 1, false),
        ("crash_window_unknown", silent.as_str(), 77, 1, false),
        ("crash_window_report", STOPPED, 101, 1, true),
    ] {
        open(Crash::of(log, End::Code(Some(code)), &reasons, &[]).expect("a bad end"), times, true);
        with(|w| {
            w.writing = writing;
            w.report.doing = if writing { "I opened the door of the workshop.".into() } else { String::new() };
        });
        crate::gui::ui_snapshots::render_page_png(name, 660, 560, |ctx, theme, state| draw_window(ctx, theme, state));
    }
    close();
}
