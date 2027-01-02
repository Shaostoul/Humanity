// Child of pages/settings_controls.rs (#[path]): the Controls page's keys, drawn headless.

use super::*;

/// One pass of the Controls page's keys and its two cards, with `events`; the frame's shapes.
fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    // Every group of keys open.
    widgets::fold::open_all(ctx, true);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 6000.0))),
        events,
        ..Default::default()
    };
    ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| {
            egui::CentralPanel::default().show(root, |ui| {
                draw_keys(ui, theme, state);
                draw_file_card(ui, theme, state);
                draw_reserved_card(ui, theme, state);
            })
        });
    })
}

/// Where `words` were drawn, if they were.
fn drawn(out: &egui::FullOutput, words: &str) -> Option<egui::Pos2> {
    out.shapes.iter().find_map(|cs| match &cs.shape {
        egui::Shape::Text(t) if t.galley.text() == words => Some(t.galley.rect.translate(t.pos.to_vec2()).center()),
        _ => None,
    })
}

fn click(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, at: egui::Pos2) {
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(at)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

fn setup() -> (egui::Context, Theme, GuiState) {
    crate::config::keep_saves_off_disk();
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    (ctx, theme, GuiState::default())
}

/// EVERY KEY THE GAME READS IS ON THE PAGE, by its words, with the file card's button and the keys
/// the operating system keeps; and the page's changes go to the person's key file, never to
/// config.json (Reset all marks the key file, not the settings).
///
/// Seen red 2026-12-08 with Reset all still marking `settings_dirty` (the page before the move):
/// "Reset all marked config.json for saving".
#[test]
fn every_key_is_listed_and_a_change_goes_to_the_key_file() {
    let (ctx, theme, mut state) = setup();
    state.prefs.keybinds.force_bind(GameAction::Inventory, false, "KeyT");
    frame(&ctx, &theme, &mut state, Vec::new());
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    for action in GameAction::ALL {
        assert!(drawn(&out, action.label()).is_some(), "{} is not on the Controls page", action.id());
    }
    assert!(drawn(&out, t("controls.open_file")).is_some(), "the button that opens the key file");
    assert!(drawn(&out, t("controls.reserved.alt_f4")).is_some(), "the keys the system keeps, with why");

    let at = drawn(&out, t("controls.reset_all")).expect("Reset all is drawn");
    state.prefs.settings_dirty = false;
    click(&ctx, &theme, &mut state, at);
    assert!(state.prefs.keybinds.is(GameAction::Inventory, "KeyI"), "Reset all put the defaults back");
    assert!(state.prefs.keybinds_dirty, "the key file is marked for writing");
    assert!(!state.prefs.settings_dirty, "Reset all marked config.json for saving");
}

/// A key file that did not read is shown with its words, so nobody needs the log.
#[test]
fn a_refused_key_file_is_shown_with_the_line_to_fix() {
    let (ctx, theme, mut state) = setup();
    state.prefs.keybind_file_problems = vec![(t("controls.person_file").to_string(), vec!["Line 3: \"Spce\" is not a key name".to_string()])];
    frame(&ctx, &theme, &mut state, Vec::new());
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(drawn(&out, "Line 3: \"Spce\" is not a key name").is_some());
    assert!(drawn(&out, &tf("controls.problem_title", &[("file", &t("controls.person_file"))])).is_some());
}

/// THE PAGE SAYS PLAINLY WHAT HAPPENS TO A KEY FILE THAT DID NOT READ (BUG-479): which lines the game
/// uses meanwhile, that a change here keeps the file in a copy first, and, once it did, where the
/// copy is.
///
/// Seen red 2026-12-09 against the page as merged: "the page does not say what a change here does
/// to a file that did not read" (it said only that the keys stay as they were).
#[test]
fn the_page_says_what_happens_to_a_refused_key_file_and_where_its_copy_went() {
    let (ctx, theme, mut state) = setup();
    state.prefs.keybind_file_problems = vec![(t("controls.person_file").to_string(), vec!["Line 3: \"Spce\" is not a key name".to_string()])];
    let kept = std::path::PathBuf::from("settings").join("keybinds.kept-1.toml");
    state.prefs.keybind_file_kept = Some(kept.clone());
    frame(&ctx, &theme, &mut state, Vec::new());
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(drawn(&out, t("controls.problem_kept_person")).is_some(), "the page does not say what a change here does to a file that did not read");
    let kept_words = tf("controls.kept_copy", &[("path", &kept.display().to_string())]);
    assert!(drawn(&out, &kept_words).is_some(), "the page does not say where the kept copy is");
}

/// ON A PHONE THE KEY FILE CARD OFFERS NO TEXT EDITOR (the seam review, 2026-12-09): a phone has none
/// to open the file in, so "Open my key file", "Show the folder" and "Open the defaults" did nothing
/// useful there (the first answered with English written in Rust). The card says so in words instead.
///
/// Seen red 2026-12-09 against the card as merged: "a phone was offered Open my key file".
#[test]
fn on_a_phone_the_key_file_card_offers_no_text_editor() {
    struct Desktop;
    impl Drop for Desktop {
        fn drop(&mut self) {
            humanity_core::platform::device::set_phone_preview_here(None);
        }
    }
    let _back = Desktop;
    humanity_core::platform::device::set_phone_preview_here(Some(true));
    let (ctx, theme, mut state) = setup();
    frame(&ctx, &theme, &mut state, Vec::new());
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    for button in ["controls.open_file", "controls.show_folder", "controls.open_defaults"] {
        assert!(drawn(&out, t(button)).is_none(), "a phone was offered {}", t(button));
    }
    assert!(drawn(&out, t("controls.phone_no_editor")).is_some(), "the card does not say a phone has no text editor");
}
