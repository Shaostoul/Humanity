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

pub(crate) fn headless() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

/// One headless frame of the title screen at a phone's size, the strip under it as on the screen.
pub(crate) fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    frame_at(egui::vec2(412.0, 915.0), ctx, theme, state, events).0
}

/// One headless frame in a window of `size` points, and the room the strip left over it.
fn frame_at(size: egui::Vec2, ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> (egui::FullOutput, egui::Rect) {
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), events, ..Default::default() };
    let mut room = egui::Rect::NOTHING;
    let out = ctx.run_pass(input, |ctx| {
        crate::gui::bottom_strip::draw_for_version(ctx, theme, state, "0.0.0-test");
        room = crate::gui::bottom_strip::room_above(ctx);
        crate::gui::pages::title::draw(ctx, theme, state);
    });
    (out, room)
}

/// Where the text drawn is exactly `text`.
pub(crate) fn exactly(shapes: &[egui::epaint::ClippedShape], text: &str) -> Option<egui::Rect> {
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

/// Is the text `text` drawn with all of it showing: inside the part its place shows, and in `room`?
fn wholly_shown(shapes: &[egui::epaint::ClippedShape], text: &str, room: egui::Rect) -> bool {
    shapes.iter().any(|cs| exactly(std::slice::from_ref(cs), text).is_some_and(|r| cs.clip_rect.intersect(room).expand(1.0).contains_rect(r)))
}

/// Press and release the pointer at `pos`, the way a finger taps.
fn tap(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, pos: egui::Pos2) {
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

/// Tap the words `text` where the last frame drew them.
pub(crate) fn tap_text(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, text: &str) {
    let out = frame(ctx, theme, state, Vec::new());
    let at = exactly(&out.shapes, text).unwrap_or_else(|| panic!("{text:?} is not drawn")).center();
    tap(ctx, theme, state, at);
}

/// A brand-new first run, on a device that names no language this app has.
pub(crate) fn first_run() -> GuiState {
    set_device_language_for_test(None);
    humanity_core::i18n::set_language("en");
    let mut state = GuiState::default();
    state.shell.onboarding_complete = false;
    state
}

/// The first thing a new person sees is the one window, its languages above every word that has to be read.
#[test]
fn a_new_first_run_starts_with_the_languages() {
    let mut state = first_run();
    assert_eq!(state.shell.onboarding_step, STEP, "a new first run does not start at the first window");
    let (ctx, theme) = headless();
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    let name = exactly(&out.shapes, t("front_door.welcome_name_label")).expect("the name is asked for in the same window");
    let japanese = exactly(&out.shapes, "日本語").expect("the languages are not drawn");
    assert!(japanese.bottom() < name.top(), "the name is asked for above the languages");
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

/// EVERY LANGUAGE AND JOIN SHOW, AND THE WARNING UNDER THEM (2026-12-28). In each language, in a
/// window of 1280 x 720 points, one of 960 x 540 (1920 x 1080 with everything at 200%) and on a
/// phone, the card stands above the unfinished-software warning, and every language's name and
/// Join show in full with nothing scrolled. Before, one language stood under another and the
/// card was centred on the whole window: with twelve of them it lay over the warning's words
/// (translation_fit_tests.rs: "Türkçe" over "Programa sin terminar").
#[test]
fn every_language_and_join_show_above_the_warning() {
    let mut wrong = Vec::new();
    for size in [egui::vec2(1280.0, 720.0), egui::vec2(960.0, 540.0), egui::vec2(412.0, 915.0)] {
        for (code, _) in humanity_core::i18n::languages() {
            let mut state = first_run();
            assert!(humanity_core::i18n::set_language(code));
            state.prefs.settings.language = code.to_string();
            let (ctx, theme) = headless();
            // The card's height is the frame before's, so a few frames until it stands still.
            let (mut out, mut room) = frame_at(size, &ctx, &theme, &mut state, Vec::new());
            for _ in 0..3 {
                (out, room) = frame_at(size, &ctx, &theme, &mut state, Vec::new());
            }
            let at = format!("{code} at {}x{}", size.x, size.y);
            assert!(room.bottom() < size.y - 5.0, "{at}: no warning is drawn, so this proves nothing");
            let card = ctx.memory(|m| m.area_rect(egui::Id::unique("onboarding"))).expect("the setup's card is drawn");
            if !room.expand(0.5).contains_rect(card) {
                wrong.push(format!("{at}: the card {card:?} leaves the room above the warning {room:?}"));
            }
            let names = humanity_core::i18n::languages().into_iter().map(|(_, name)| name);
            for words in names.chain([t("front_door.welcome_join")]) {
                if !wholly_shown(&out.shapes, words, room.intersect(card)) {
                    wrong.push(format!("{at}: {words:?} is not all shown"));
                }
            }
        }
    }
    humanity_core::i18n::set_language("en");
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

/// THE LAST LINK CAN BE REACHED IN A SMALL WINDOW TOO (2027-01-02, after the sentence about 18 had pushed the links at the
/// bottom below a phone's edge). A window of 960 x 540 points, one of 640 x 360 (1280 x 720 with everything at 200%), a
/// phone, and a phone with everything at 150% and at 200%; in English, German and the language with the longest title;
/// with the letters as they come and as large as the Theme page makes them (data/gui/looks/ranges.json). What does not
/// fit scrolls: with the wheel turned to the end the last link shows in full above the warning. Some of these have to
/// need the wheel, or this proves nothing.
#[test]
fn the_last_link_can_be_reached_in_a_small_window() {
    let (mut wrong, mut needed) = (Vec::new(), 0);
    let longest = humanity_core::i18n::languages()
        .into_iter()
        .map(|(code, _)| code)
        .max_by_key(|code| {
            humanity_core::i18n::set_language(code);
            t("front_door.welcome_title").chars().count()
        })
        .expect("a language");
    let sizes = [(960.0, 540.0), (640.0, 360.0), (412.0, 915.0), (275.0, 610.0), (206.0, 457.0)].map(|(w, h)| egui::vec2(w, h));
    for (size, large) in sizes.into_iter().flat_map(|size| [(size, false), (size, true)]) {
        for code in ["en", "de", longest] {
            let mut state = first_run();
            assert!(humanity_core::i18n::set_language(code));
            state.prefs.settings.language = code.to_string();
            let (ctx, mut theme) = headless();
            if large {
                (theme.font_size_title, theme.font_size_body, theme.font_size_small) = (48.0, 24.0, 16.0);
                theme.apply_to_egui(&ctx);
            }
            let (mut out, mut room) = frame_at(size, &ctx, &theme, &mut state, Vec::new());
            for _ in 0..3 {
                (out, room) = frame_at(size, &ctx, &theme, &mut state, Vec::new());
            }
            let last = t("onboarding.protected_link");
            needed += usize::from(!wholly_shown(&out.shapes, last, room));
            frame_at(size, &ctx, &theme, &mut state, vec![egui::Event::PointerMoved(room.center())]);
            for _ in 0..6 {
                let wheel = egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -600.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: egui::Modifiers::default(),
                };
                frame_at(size, &ctx, &theme, &mut state, vec![wheel]);
                // The wheel's way is spread over the frames after it.
                for _ in 0..20 {
                    (out, room) = frame_at(size, &ctx, &theme, &mut state, Vec::new());
                }
            }
            if !wholly_shown(&out.shapes, last, room) {
                let letters = if large { "the largest" } else { "the usual" };
                wrong.push(format!("{code} at {}x{}, {letters} letters: {last:?} cannot be reached; it is at {:?}, the room is {room:?}", size.x, size.y, exactly(&out.shapes, last)));
            }
        }
    }
    humanity_core::i18n::set_language("en");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(needed > 0, "every size showed the last link at once");
}

/// More languages will come: forty of them stand in rows, several to a row where there is room,
/// none over another and none past the sides.
#[test]
fn a_longer_list_of_languages_stands_in_rows() {
    let names: Vec<String> = (1..=40).map(|i| format!("Language {i}")).collect();
    let list: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), n.as_str())).collect();
    for (width, at_least) in [(150.0, 1), (380.0, 2), (CARD_WIDTH, 4)] {
        let (ctx, theme) = headless();
        let mut place = egui::Rect::NOTHING;
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 4000.0))), ..Default::default() };
        let out = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|ui| {
                ui.allocate_ui(egui::vec2(width, 0.0), |ui| {
                    place = ui.max_rect();
                    language_list(ui, &theme, &list, "Language 1");
                });
            });
        });
        let drawn: Vec<egui::Rect> = names.iter().map(|n| exactly(&out.shapes, n).unwrap_or_else(|| panic!("{n} is not drawn"))).collect();
        for (i, a) in drawn.iter().enumerate() {
            assert!(a.left() >= place.left() && a.right() <= place.right(), "{width} wide: {} at {a:?} runs past the sides of {place:?}", names[i]);
            assert!(drawn[i + 1..].iter().all(|b| !a.intersects(*b)), "{width} wide: {} lies over another", names[i]);
        }
        // Level with the first, give or take a point: the chosen button has no edge line, so its
        // words stand one point higher than its neighbours'.
        let in_first_row = drawn.iter().filter(|r| (r.top() - drawn[0].top()).abs() < r.height() / 2.0).count();
        assert!(in_first_row >= at_least, "{width} wide: {in_first_row} to a row, {at_least} fit");
    }
}

/// A tap applies the language at once (the window's own words change with it), and Join keeps it:
/// saved with the settings.
#[test]
fn a_tapped_language_is_applied_and_join_saves_it() {
    let mut state = first_run();
    let (ctx, theme) = headless();
    tap_text(&ctx, &theme, &mut state, "Español");
    assert_eq!(humanity_core::i18n::language(), "es", "the tapped language is not the one in use");
    assert_eq!(state.prefs.settings.language, "es", "the setting does not hold the tapped language");
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(t("front_door.welcome_join") != "Join the community" && exactly(&out.shapes, t("front_door.welcome_join")).is_some(), "the window's button is not in the chosen language");

    state.profile.user_name = "Ada".into();
    crate::gui::pages::own_name::first_run::answered(&mut state, serde_json::json!({ "refused": null }));
    tap_text(&ctx, &theme, &mut state, t("front_door.welcome_join"));
    assert_ne!(state.shell.onboarding_step, STEP, "Join does not go on");
    assert!(state.prefs.settings_dirty, "Join does not save the choice");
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

/// "What is protected, and what is not" opens the page in a window over the first one, never leaving it.
#[test]
fn what_is_protected_opens_over_the_first_window() {
    let mut state = first_run();
    state.shell.active_page = crate::gui::GuiPage::Title;
    state.tools.library = crate::gui::load_library(std::path::Path::new("data")).sections;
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
    assert_eq!(state.shell.onboarding_step, STEP, "the window under it went on by itself");
}
