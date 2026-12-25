//! The press-and-hold controls: held down, and with Settings' "Press once instead of holding".

use super::*;

/// Drive one hold control of a second for `passes` passes of a tenth of a second, `press`ing the pointer on it or
/// letting go as each pass says (None: nothing happens); the passes on which it fired. `shown` false: the
/// control is not on the screen that pass.
fn drive(once: bool, passes: &[(Option<bool>, bool)]) -> Vec<usize> {
    let ctx = crate::gui::headless::context();
    let at = egui::pos2(50.0, 50.0);
    let mut fired = Vec::new();
    // A first pass, so the control is there to be pressed.
    for (i, (press, shown)) in std::iter::once(&(None, true)).chain(passes).enumerate() {
        let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))), time: Some(i as f64 * 0.1), ..Default::default() };
        input.events.push(egui::Event::PointerMoved(at));
        if let Some(pressed) = press {
            input.events.push(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: *pressed, modifiers: Default::default() });
        }
        let _ = ctx.run_pass(input, |ctx| {
            set_press_once(ctx, once);
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    let id = egui::Id::unique("hold_test");
                    if *shown {
                        let resp = ui.interact(egui::Rect::from_center_size(at, egui::vec2(60.0, 30.0)), id.with("hold"), egui::Sense::click_and_drag());
                        let holding = held_on(ui, id, &resp);
                        if hold_step(ui, id, holding, 1.0).1 {
                            fired.push(i);
                        }
                    }
                });
            });
        });
    }
    fired
}

/// HELD AS EVER: a press that lasts fires once in its second, and one let go early never does. PRESSED ONCE: a
/// click starts it and it fires by itself, once; a second click before that stops it; and one whose page shuts
/// has stopped, so it never fires when the page opens again.
#[test]
fn a_hold_control_can_be_pressed_once_instead() {
    let nothing = |n: usize| vec![(None, true); n];
    let click = || vec![(Some(true), true), (Some(false), true)];
    let then = |parts: Vec<Vec<(Option<bool>, bool)>>| parts.concat();

    assert_eq!(drive(false, &then(vec![vec![(Some(true), true)], nothing(11), vec![(Some(false), true)], nothing(20)])).len(), 1, "held for a second");
    assert!(drive(false, &then(vec![click(), nothing(30)])).is_empty(), "a click is no hold");

    assert_eq!(drive(true, &then(vec![click(), nothing(30)])).len(), 1, "pressed once: it runs by itself and fires once");
    assert!(drive(true, &then(vec![click(), nothing(4), click(), nothing(30)])).is_empty(), "a second press stops it");
    assert!(drive(true, &then(vec![click(), nothing(4), vec![(None, false); 3], nothing(30)])).is_empty(), "its page shut: stopped");
}
