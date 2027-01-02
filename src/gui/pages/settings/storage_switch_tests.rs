// Child of pages/settings/storage_switch.rs (#[path]): the storage switch drawn headlessly, its copy
// on the worker beside the drawing thread (BUG-489) and its wait for the app's own node (BUG-488).
// Each test's switch is a `Phase` of its own and its jobs stand in for the copy, so no test touches
// a real folder or the window's switch. Every test was seen failing on purpose once; the break and
// what it said are at the test.

use super::*;
use std::time::Instant;

fn headless() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    (ctx, theme)
}

/// One headless frame of the switch's lines as the page draws them (`draw`, with this test's phase,
/// a per-user install, and whether the app's own node holds its database): its output, whether the
/// files moved on it, and whether the person confirmed the switch on it.
fn frame(ctx: &egui::Context, theme: &Theme, phase: &mut Phase, node_busy: bool, events: Vec<egui::Event>) -> (egui::FullOutput, bool, bool) {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1000.0, 700.0))), events, ..Default::default() };
    let moved = poll(phase);
    let mut confirmed = false;
    let out = ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| {
            egui::CentralPanel::default().show(root, |ui| confirmed |= draw_phase(ui, theme, HintDisplay::Always, phase, node_busy, StorageMode::Installed));
        });
    });
    (out, moved, confirmed)
}

/// Two quiet frames (egui lays out on the first), the second's output.
fn settled(ctx: &egui::Context, theme: &Theme, phase: &mut Phase, node_busy: bool) -> egui::FullOutput {
    frame(ctx, theme, phase, node_busy, Vec::new());
    frame(ctx, theme, phase, node_busy, Vec::new()).0
}

/// Click at `pos` the way a person does (move, press, release: three frames). True when the switch
/// was confirmed on one of them.
fn click_at(ctx: &egui::Context, theme: &Theme, phase: &mut Phase, node_busy: bool, pos: egui::Pos2) -> bool {
    let m = egui::Modifiers::default();
    let a = frame(ctx, theme, phase, node_busy, vec![egui::Event::PointerMoved(pos)]).2;
    let b = frame(ctx, theme, phase, node_busy, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]).2;
    let c = frame(ctx, theme, phase, node_busy, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]).2;
    a || b || c
}

/// Every text the frame drew, with where.
fn texts(out: &egui::FullOutput) -> Vec<(String, egui::Rect)> {
    fn visit(shape: &egui::Shape, all: &mut Vec<(String, egui::Rect)>) {
        match shape {
            egui::Shape::Text(t) => all.push((t.galley.text().to_string(), t.galley.rect.translate(t.pos.to_vec2()))),
            egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, all)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    for cs in &out.shapes {
        visit(&cs.shape, &mut all);
    }
    all
}

fn drawn(out: &egui::FullOutput, words: &str) -> bool {
    texts(out).iter().any(|(t, _)| t == words)
}

/// Where the text exactly `words` was drawn (the first).
fn at(out: &egui::FullOutput, words: &str) -> egui::Pos2 {
    texts(out).into_iter().find(|(t, _)| t == words).unwrap_or_else(|| panic!("{words:?} is drawn; drawn: {:?}", texts(out).into_iter().map(|(t, _)| t).collect::<Vec<_>>())).1.center()
}

/// Press the switch and then confirm it, the way a person does; the phase has not started yet.
fn press_and_confirm(ctx: &egui::Context, theme: &Theme, phase: &mut Phase) {
    let out = settled(ctx, theme, phase, false);
    assert!(!click_at(ctx, theme, phase, false, at(&out, t("storage_switch.to_portable"))), "the first press only asks");
    let out = settled(ctx, theme, phase, false);
    assert!(click_at(ctx, theme, phase, false, at(&out, t("storage_switch.confirm"))), "\"Yes, move my files\" confirms the switch");
}

/// Wait (at most `secs`) for `done` to hold, polling the phase as each frame does.
fn wait_for(secs: u64, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(secs);
    while !done() {
        assert!(Instant::now() < deadline, "still waiting after {secs} s");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// THE DRAWING THREAD NEVER WAITS ON THE COPY (BUG-489, 2026-12-09). A switch whose copy is held
/// until the test lets it go, as copying gigabytes of AI models holds the worker: starting it returns
/// at once, and the page shows how far the copy has got with no restart prompt and no second switch;
/// once the copy finishes, what it copied and the restart prompt, on the frame that says the files
/// moved (the one the page saves the settings into their new place on).
/// Seen red first with the copy run inside start(), the way the click ran it until then:
///   starting the switch waited 5.0106947s for the copy: the app stood still
#[test]
fn the_copy_runs_beside_the_drawing_thread_and_the_restart_prompt_waits_for_it() {
    let (ctx, theme) = headless();
    let mut phase = Phase::default();
    press_and_confirm(&ctx, &theme, &mut phase);
    let (release, held) = mpsc::channel::<()>();
    let began = Instant::now();
    start(&mut phase, move |p: &SwitchProgress| -> Outcome {
        p.total_bytes.store(4_000_000_000, Ordering::Relaxed);
        p.copied_bytes.store(1_000_000_000, Ordering::Relaxed);
        // Held until the test lets go, five seconds at most: a copy run inside start() then fails
        // this test instead of hanging it.
        let _ = held.recv_timeout(Duration::from_secs(5));
        Ok(1234)
    });
    let waited = began.elapsed();
    assert!(waited < Duration::from_secs(1), "starting the switch waited {waited:?} for the copy: the app stood still");
    let Phase::Copying { progress, .. } = &phase else { panic!("not copying once started: {phase:?}") };
    let progress = progress.clone();
    wait_for(5, || progress.copied_bytes.load(Ordering::Relaxed) > 0);

    let out = settled(&ctx, &theme, &mut phase, false);
    let size = widgets::file_browser::human_size;
    let copying = tf("storage_switch.copying", &[("done", &size(1_000_000_000)), ("total", &size(4_000_000_000))]);
    assert!(drawn(&out, &copying), "the progress line says how far the copy has got: {copying:?}");
    assert!(!drawn(&out, t("storage_switch.restart")), "no restart prompt while the files are still copying");
    assert!(!drawn(&out, t("storage_switch.to_portable")), "no second switch while one copies");

    release.send(()).unwrap();
    let mut moved_on = 0;
    wait_for(5, || {
        moved_on += usize::from(frame(&ctx, &theme, &mut phase, false, Vec::new()).1);
        matches!(phase, Phase::Finished(_))
    });
    moved_on += usize::from(frame(&ctx, &theme, &mut phase, false, Vec::new()).1);
    let (out, moved, _) = frame(&ctx, &theme, &mut phase, false, Vec::new());
    moved_on += usize::from(moved);
    assert_eq!(moved_on, 1, "the files moved on exactly one frame");
    assert!(drawn(&out, t("storage_switch.restart")), "the restart prompt, once the copy finished");
    assert!(drawn(&out, &tn("storage_switch.copied", 1234, &[])), "what the copy copied");
    assert!(!drawn(&out, &copying), "the progress line is gone");
}

/// THE APP'S OWN NODE IS STOPPED BEFORE THE SWITCH COPIES (BUG-488, 2026-12-09). While it runs it
/// writes its database the whole time, and what it wrote after the copy would stay behind in the old
/// folder: the confirmation says to stop it first and offers no "Yes, move my files"; with the node
/// stopped it offers it again.
/// Seen red first with the node ignored (the button offered, no words about it):
///   the switch says to stop the node first
#[test]
fn a_running_node_of_the_apps_own_is_stopped_before_the_switch_copies() {
    let (ctx, theme) = headless();
    let mut phase = Phase::default();
    let out = settled(&ctx, &theme, &mut phase, true);
    click_at(&ctx, &theme, &mut phase, true, at(&out, t("storage_switch.to_portable")));
    let out = settled(&ctx, &theme, &mut phase, true);
    assert!(drawn(&out, t("storage_switch.node_running")), "the switch says to stop the node first");
    assert!(!drawn(&out, t("storage_switch.confirm")), "and offers no copy while the node writes");
    assert!(drawn(&out, t("common.cancel")), "Cancel is still there");
    let out = settled(&ctx, &theme, &mut phase, false);
    assert!(!drawn(&out, t("storage_switch.node_running")), "the node stopped: no words about it");
    assert!(drawn(&out, t("storage_switch.confirm")), "the node stopped: the switch is offered");
}

/// A COPY THAT FAILS CHANGES NOTHING AND CAN BE TRIED AGAIN: the reason is shown, the switch is
/// offered again, and no restart prompt; a worker that dies without an answer says so the same way.
/// Seen red first with a failure drawn as a finished switch (its words at the "moved" arm):
///   the reason is shown
#[test]
fn a_failed_copy_says_why_and_offers_the_switch_again() {
    let (ctx, theme) = headless();
    let mut phase = Phase::default();
    press_and_confirm(&ctx, &theme, &mut phase);
    start(&mut phase, |_| Err("the disk is full".to_string()));
    wait_for(5, || {
        frame(&ctx, &theme, &mut phase, false, Vec::new());
        matches!(phase, Phase::Finished(_))
    });
    let out = settled(&ctx, &theme, &mut phase, false);
    assert!(drawn(&out, &tf("storage_switch.failed", &[("why", &"the disk is full")])), "the reason is shown");
    assert!(drawn(&out, t("storage_switch.to_portable")), "the switch is offered again");
    assert!(!drawn(&out, t("storage_switch.restart")), "nothing switched, so no restart prompt");

    let mut phase = Phase::default();
    start(&mut phase, |_| panic!("a worker that dies on purpose (this test)"));
    wait_for(5, || {
        poll(&mut phase);
        matches!(phase, Phase::Finished(_))
    });
    let out = settled(&ctx, &theme, &mut phase, false);
    let stopped = tf("storage_switch.failed", &[("why", &t("storage_switch.worker_stopped"))]);
    assert!(drawn(&out, &stopped), "a worker gone without an answer: {stopped:?}");
}
