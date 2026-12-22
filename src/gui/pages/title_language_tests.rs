//! The first run's language step (title_language.rs): first of all the steps, every language
//! file listed by its own name, a tap applies the language and Continue keeps it; the device's
//! language preselected once. Drawn and tapped headlessly at a phone's size, as the title screen
//! draws it. The website's twin is scripts/tests/first-run-language-web.test.js.
//!
//! A test build chooses a language for its own thread only (humanity_core::i18n `CHOSEN_HERE`), so
//! these taps never change the words the tests beside them read.
//!
//! RED FIRST (2026-12-08). With a new `GuiState` starting on the welcome step (0) as before:
//! "a new first run does not start at the language step". With `apply` keeping the setting but
//! not choosing the language: "the tapped language is not the one in use" (left: "en", right:
//! "es"). With Continue not marking the settings for saving: "Continue does not save the choice".

use super::*;
use crate::gui::theme::Theme;

fn headless() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

/// One headless frame of the title screen at a phone's size, the strip under it as on the screen.
fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(412.0, 915.0))),
        events,
        ..Default::default()
    };
    ctx.run_pass(input, |ctx| {
        crate::gui::bottom_strip::draw_for_version(ctx, theme, state, "0.0.0-test");
        crate::gui::pages::title::draw(ctx, theme, state);
    })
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

/// Tap the words `text` where the last frame drew them.
fn tap_text(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, text: &str) {
    let out = frame(ctx, theme, state, Vec::new());
    let at = exactly(&out.shapes, text).unwrap_or_else(|| panic!("{text:?} is not drawn")).center();
    tap(ctx, theme, state, at);
}

/// A brand-new first run, on a device that names no language this app has.
fn first_run() -> GuiState {
    set_device_language_for_test(None);
    humanity_core::i18n::set_language("en");
    let mut state = GuiState::default();
    state.shell.onboarding_complete = false;
    state
}

/// The first thing a new person sees is the language step, before the welcome (and before the
/// storage chooser on a fresh computer).
#[test]
fn a_new_first_run_starts_at_the_language_step() {
    let mut state = first_run();
    assert_eq!(state.shell.onboarding_step, STEP, "a new first run does not start at the language step");
    let (ctx, theme) = headless();
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(exactly(&out.shapes, t("onboarding.language_title")).is_some(), "the step's heading is not drawn");
    assert!(exactly(&out.shapes, t("onboarding.language_untranslated")).is_some(), "the line about untranslated words is not drawn");
    assert!(exactly(&out.shapes, "HumanityOS").is_none(), "the welcome is drawn before the language was chosen");
}

/// Every language file is offered, each by its own name: the list is the files', not the code's.
#[test]
fn every_language_file_is_offered_by_its_own_name() {
    let mut state = first_run();
    let (ctx, theme) = headless();
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    let langs = humanity_core::i18n::languages();
    assert!(langs.len() >= 5, "the shipped language files: {langs:?}");
    for (code, name) in &langs {
        assert!(exactly(&out.shapes, name).is_some(), "{code} is not offered as {name:?}");
    }
    assert!(langs.iter().any(|(_, n)| *n == "Español") && langs.iter().any(|(_, n)| *n == "日本語"), "the names are the languages' own");
}

/// A tap applies the language at once (the step's own words change with it), and Continue keeps
/// it: saved with the settings, then the welcome.
#[test]
fn a_tapped_language_is_applied_and_continue_saves_it() {
    let mut state = first_run();
    let (ctx, theme) = headless();
    tap_text(&ctx, &theme, &mut state, "Español");
    assert_eq!(humanity_core::i18n::language(), "es", "the tapped language is not the one in use");
    assert_eq!(state.prefs.settings.language, "es", "the setting does not hold the tapped language");
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(exactly(&out.shapes, "Elige tu idioma").is_some(), "the step's heading is not in the chosen language");

    tap_text(&ctx, &theme, &mut state, t("onboarding.language_continue"));
    assert_eq!(state.shell.onboarding_step, 0, "Continue does not go on to the welcome");
    assert!(state.prefs.settings_dirty, "Continue does not save the choice");
    assert_eq!(crate::config::AppConfig::from_gui_state(&state).language, "es", "the saved settings do not carry the language");
    humanity_core::i18n::set_language("en");
}

/// Chinese was translated by AI, and the step says so as soon as it is chosen, in Chinese, with how
/// to correct a line; English, which people wrote, says nothing of the kind.
#[test]
fn a_language_ai_translated_says_so() {
    let mut state = first_run();
    let (ctx, theme) = headless();
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(exactly(&out.shapes, t("settings.language_by_ai")).is_none(), "English says AI translated it");
    tap_text(&ctx, &theme, &mut state, "简体中文");
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(t("settings.language_by_ai").contains("AI"));
    assert!(exactly(&out.shapes, t("settings.language_by_ai")).is_some(), "nothing says AI made the Chinese");
    humanity_core::i18n::set_language("en");
}

/// The device's language is preselected the first time the step is drawn, and only then: a later
/// tap on English stays English, and a language chosen before (an unfinished first run's) stands.
#[test]
fn the_device_language_is_preselected_once() {
    let mut state = first_run();
    set_device_language_for_test(Some("fr"));
    let (ctx, theme) = headless();
    frame(&ctx, &theme, &mut state, Vec::new());
    assert_eq!(state.prefs.settings.language, "fr", "the device's language is not preselected");
    assert_eq!(humanity_core::i18n::language(), "fr");
    tap_text(&ctx, &theme, &mut state, "English");
    frame(&ctx, &theme, &mut state, Vec::new());
    assert_eq!(state.prefs.settings.language, "en", "the preselection overrode the person's own tap");

    let mut earlier = first_run();
    earlier.prefs.settings.language = "es".into();
    set_device_language_for_test(Some("fr"));
    frame(&ctx, &theme, &mut earlier, Vec::new());
    assert_eq!(earlier.prefs.settings.language, "es", "a language chosen before was replaced by the device's");
    set_device_language_for_test(None);
    humanity_core::i18n::set_language("en");
}

/// The welcome goes back to the language step, and its "What is protected, and what is not" opens
/// the page in a window over the setup, never leaving it.
#[test]
fn the_welcome_goes_back_to_the_language_and_opens_what_is_protected_over_the_setup() {
    let mut state = first_run();
    state.shell.active_page = crate::gui::GuiPage::Title;
    state.tools.library = crate::gui::load_library(std::path::Path::new("data")).sections;
    state.shell.onboarding_step = 0;
    let (ctx, theme) = headless();
    tap_text(&ctx, &theme, &mut state, t("onboarding.protected_link"));
    assert_eq!(state.shell.active_page, crate::gui::GuiPage::Title, "the link left the setup");
    assert_eq!(
        crate::gui::bottom_strip::setup_window_slug(&ctx).as_deref(),
        Some(crate::gui::pages::title::PROTECTED_SLUG),
        "the page did not open in a window over the setup"
    );
    // A tap beside the window, on its shade, closes it (its Close is at the end of a long page).
    frame(&ctx, &theme, &mut state, Vec::new());
    tap(&ctx, &theme, &mut state, egui::pos2(1.0, 450.0));
    assert_eq!(crate::gui::bottom_strip::setup_window_slug(&ctx), None, "a tap beside the window did not close it");
    tap_text(&ctx, &theme, &mut state, t("onboarding.back"));
    assert_eq!(state.shell.onboarding_step, STEP, "Back on the welcome does not go to the language step");
}
