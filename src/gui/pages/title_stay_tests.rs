//! The first run's offer of staying connected (title_stay.rs): shown once, on a phone, after a
//! server was chosen; off unless the person presses Turn on.

use super::*;
use crate::gui::theme::Theme;

fn headless() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

/// One headless frame of the first-run card (as the title screen draws it), at a phone's size.
fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(412.0, 915.0))),
        events,
        ..Default::default()
    };
    ctx.run_pass(input, |ctx| crate::gui::pages::title::draw(ctx, theme, state))
}

/// Where the text drawn is exactly `text`.
fn exactly(shapes: &[egui::epaint::ClippedShape], text: &str) -> Option<egui::Rect> {
    fn walk(shape: &egui::Shape, text: &str, found: &mut Option<egui::Rect>) {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == text => *found = Some(t.galley.rect.translate(t.pos.to_vec2())),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, text, found)),
            _ => {}
        }
    }
    let mut found = None;
    shapes.iter().for_each(|cs| walk(&cs.shape, text, &mut found));
    found
}

/// Press and release the pointer at `pos`, the way a finger taps.
fn tap(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, pos: egui::Pos2) {
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

/// A first run on a phone with a server chosen, at the offer.
fn at_the_offer() -> GuiState {
    let mut state = GuiState::default();
    state.shell.onboarding_complete = false;
    state.servers.server_connected = true;
    state.shell.onboarding_step = after_identity(&state);
    state
}

/// The offer comes after Join only on a phone with a server to be told by: never on a
/// desktop, and never with no server, where nothing could arrive. Seen red 2026-11-30
/// with `offered` answering `server_connected` alone: "a desktop is never offered staying
/// connected".
#[test]
fn the_offer_comes_only_on_a_phone_after_a_server_was_chosen() {
    let mut state = GuiState::default();
    state.servers.server_connected = true;
    humanity_core::platform::device::set_phone_preview_here(Some(false));
    assert_eq!(after_identity(&state), READY, "a desktop is never offered staying connected");
    humanity_core::platform::device::set_phone_preview_here(Some(true));
    assert_eq!(after_identity(&state), STEP, "a phone with a server chosen is offered staying connected");
    state.servers.server_connected = false;
    assert_eq!(after_identity(&state), STEP, "the server the chat dials by itself is a server too");
    state.servers.server_url.clear();
    assert_eq!(after_identity(&state), READY, "with no server chosen nothing could arrive: no offer");
    humanity_core::platform::device::set_phone_preview_here(None);
}

/// Not now leaves staying connected off and moves on to the ready step, and the offer is not
/// drawn again on the frames after (it shows once). Seen red 2026-11-30 with `choose` setting
/// the switch whatever was pressed: "Not now must leave staying connected off".
#[test]
fn not_now_leaves_it_off_and_the_offer_shows_once() {
    humanity_core::platform::device::set_phone_preview_here(Some(true));
    let (ctx, theme) = headless();
    let mut state = at_the_offer();
    assert_eq!(state.shell.onboarding_step, STEP);
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(exactly(&out.shapes, t("onboarding.stay_title")).is_some(), "the offer's question is drawn");
    assert!(exactly(&out.shapes, t("onboarding.stay_notices")).is_some(), "the step says why Android will ask about notifications");
    let not_now = exactly(&out.shapes, t("onboarding.stay_off")).expect("Not now is drawn");
    let asked = crate::notifications::stay_connected::ASKED.with(|n| n.get());
    tap(&ctx, &theme, &mut state, not_now.center());
    assert!(!state.prefs.settings.notifications.stay_connected, "Not now must leave staying connected off");
    // Notices are wanted either way (2026-12-01, BUG-447). Seen red 2026-12-01 with only Turn on
    // asking: "Not now must still ask Android to allow notifications".
    assert_eq!(crate::notifications::stay_connected::ASKED.with(|n| n.get()), asked + 1, "Not now must still ask Android to allow notifications");
    assert_eq!(state.shell.onboarding_step, READY, "the ready step follows the answer");
    for _ in 0..3 {
        let out = frame(&ctx, &theme, &mut state, Vec::new());
        assert!(exactly(&out.shapes, t("onboarding.stay_title")).is_none(), "the offer shows once: answered, it is not drawn again");
    }
    humanity_core::platform::device::set_phone_preview_here(None);
}

/// Staying connected is on only after the person presses Turn on: drawing the offer, and every
/// frame of the first run before the answer, leave it off. Seen red 2026-11-30 with the step
/// turning it on as it was drawn: "drawing the offer must not turn it on".
#[test]
fn it_is_on_only_when_the_person_turns_it_on() {
    humanity_core::platform::device::set_phone_preview_here(Some(true));
    let (ctx, theme) = headless();
    let mut state = at_the_offer();
    let mut out = frame(&ctx, &theme, &mut state, Vec::new());
    for _ in 0..2 {
        out = frame(&ctx, &theme, &mut state, Vec::new());
    }
    assert!(!state.prefs.settings.notifications.stay_connected, "drawing the offer must not turn it on");
    let on = exactly(&out.shapes, t("onboarding.stay_on")).expect("Turn on is drawn");
    tap(&ctx, &theme, &mut state, on.center());
    assert!(state.prefs.settings.notifications.stay_connected, "Turn on turns staying connected on");
    assert_eq!(state.shell.onboarding_step, READY);
    humanity_core::platform::device::set_phone_preview_here(None);
}
