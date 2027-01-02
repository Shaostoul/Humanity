//! One number, one sentence, one yes (gui/age.rs; GitHub #285).

use super::*;
use crate::config::AppConfig;
use crate::gui::pages::title::language::tests::{exactly, first_run, frame, headless, tap_text};
use crate::gui::world_line::{draw_card, Ask, Wait};

/// THE FIRST WINDOW SAYS IT, with the number of the file, and joining under it is the yes, which the next start still knows.
///
/// Seen red 2027-01-02, with the line out of the window ("the first window does not say how old one must be"), and with the yes not
/// written to config.json ("asked again after a restart").
#[test]
fn the_first_window_says_it_and_joining_is_the_yes() {
    let mut state = first_run();
    let (ctx, theme) = headless();
    let out = frame(&ctx, &theme, &mut state, Vec::new());
    assert!(line().contains(&to_join().to_string()) && !line().contains("{{"), "the sentence has no number: {}", line());
    assert!(exactly(&out.shapes, &line()).is_some(), "the first window does not say how old one must be");
    assert!(!state.said_old_enough(), "yes was said for them");

    state.profile.user_name = "Ada".into();
    crate::gui::pages::own_name::first_run::answered(&mut state, serde_json::json!({ "refused": null }));
    tap_text(&ctx, &theme, &mut state, t("front_door.welcome_join"));
    assert!(state.said_old_enough(), "joining is not the yes");

    let json = serde_json::to_string(&AppConfig::from_gui_state(&state)).unwrap();
    let mut next = GuiState::default();
    serde_json::from_str::<AppConfig>(&json).unwrap().apply_to_gui_state(&mut next);
    assert!(next.said_old_enough(), "asked again after a restart");
    // Another number than the one they said yes to.
    next.shell.said_old_enough = to_join() - 1;
    assert!(!next.said_old_enough(), "a yes to a lower number counts for a higher one");
}

/// WHOEVER HAS AN ACCOUNT WITHOUT HAVING SAID IT is asked before the shared world, and both answers can be given (what the
/// answers do: engine/world_line.rs `act`; that nobody joins before: home_plot.rs `the_join_waits_for_the_world_and_its_ship`).
///
/// Seen red 2027-01-02 with the two buttons giving the same answer: "No does not say no".
#[test]
fn the_question_before_the_shared_world() {
    let (ctx, theme) = headless();
    let mut state = GuiState::default();
    for (button, yes) in [(words("line.age_yes"), true), (t("line.age_no").to_string(), false)] {
        state.world_people.line.wait = Some(Wait::Age);
        assert!(state.world_people.line.asks(), "the question opens no window in the world");
        let mut draw = |events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 400.0))), events, ..Default::default() };
            ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| draw_card(ui, &theme, &mut state));
                });
            })
        };
        let out = draw(Vec::new());
        assert!(exactly(&out.shapes, &words("line.age_title")).is_some(), "nothing asks how old they are");
        let at = exactly(&out.shapes, &button).unwrap_or_else(|| panic!("no button says {button}")).center();
        for pressed in [true, false] {
            draw(vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() },
            ]);
        }
        assert_eq!(state.world_people.line.asked.take(), Some(Ask::OldEnough(yes)), "{button} does not say {}", if yes { "yes" } else { "no" });
    }
}
