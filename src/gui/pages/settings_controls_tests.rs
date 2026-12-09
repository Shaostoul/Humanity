// Child of pages/settings_controls.rs (#[path]): the Controls page's keys, drawn headless.

use super::*;

/// One pass of the Controls page's keys and its two cards, with `events`; the frame's shapes.
fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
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
    state.keybinds.force_bind(GameAction::Inventory, false, "KeyT");
    frame(&ctx, &theme, &mut state, Vec::new());
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    for action in GameAction::ALL {
        assert!(drawn(&out, action.label()).is_some(), "{} is not on the Controls page", action.id());
    }
    assert!(drawn(&out, t("controls.open_file")).is_some(), "the button that opens the key file");
    assert!(drawn(&out, t("controls.reserved.alt_f4")).is_some(), "the keys the system keeps, with why");

    let at = drawn(&out, t("controls.reset_all")).expect("Reset all is drawn");
    state.settings_dirty = false;
    click(&ctx, &theme, &mut state, at);
    assert!(state.keybinds.is(GameAction::Inventory, "KeyI"), "Reset all put the defaults back");
    assert!(state.keybinds_dirty, "the key file is marked for writing");
    assert!(!state.settings_dirty, "Reset all marked config.json for saving");
}

/// A key file that did not read is shown with its words, so nobody needs the log.
#[test]
fn a_refused_key_file_is_shown_with_the_line_to_fix() {
    let (ctx, theme, mut state) = setup();
    state.keybind_file_problems = vec![(t("controls.person_file").to_string(), vec!["Line 3: \"Spce\" is not a key name".to_string()])];
    frame(&ctx, &theme, &mut state, Vec::new());
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(drawn(&out, "Line 3: \"Spce\" is not a key name").is_some());
    assert!(drawn(&out, &tf("controls.problem_title", &[("file", &t("controls.person_file"))])).is_some());
}
