// Child of server_settings.rs: the line under the page carries its own kind, said by whoever
// writes it, and the banner draws that kind, never one read out of the words (BUG-527). Each test
// was seen red once on purpose, recorded at the test.

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;

/// One context with the app's fonts and theme, the way the page is drawn.
fn page() -> (egui::Context, Theme) {
    crate::config::keep_saves_off_disk();
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

/// One headless frame of `draw` in a plain panel wide enough for the Roles editor's columns and
/// tall enough for its add-a-role form (a widget below the screen is not painted, so not found).
fn frame(ctx: &egui::Context, events: Vec<egui::Event>, draw: impl FnOnce(&mut egui::Ui)) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(2400.0, 3000.0))),
        events,
        ..Default::default()
    };
    let mut draw = Some(draw);
    ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| {
            egui::CentralPanel::default().show(root, |ui| {
                if let Some(d) = draw.take() {
                    d(ui)
                }
            })
        });
    })
}

/// Every text a frame painted, to say what was there when a lookup fails.
fn texts(out: &egui::FullOutput) -> Vec<String> {
    fn walk(shape: &egui::Shape, into: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => into.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, into)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    out.shapes.iter().for_each(|cs| walk(&cs.shape, &mut all));
    all
}

/// Every stroke colour of the rectangles a frame painted (the alert banner's border is its kind's
/// accent).
fn rect_strokes(out: &egui::FullOutput) -> Vec<Color32> {
    fn walk(shape: &egui::Shape, into: &mut Vec<Color32>) {
        match shape {
            egui::Shape::Rect(r) => into.push(r.stroke.color),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, into)),
            _ => {}
        }
    }
    let mut colours = Vec::new();
    out.shapes.iter().for_each(|cs| walk(&cs.shape, &mut colours));
    colours
}

/// A REFUSED ROLE IS SAID AS A PROBLEM: Create on the add-a-role form with no id, clicked the way
/// an admin does (move, press, release), is refused with the role-id rule, and the line says it is
/// an error, so the banner is drawn red.
///
/// Seen red 2026-12-15 with that writer made `StatusLine::done`: "left: StatusLine { text: \"Role
/// id must be non-empty alphanumeric ...\", kind: Success } / right: ... kind: Error }".
#[test]
fn a_refused_role_is_said_as_a_problem() {
    let (ctx, theme) = page();
    let mut state = GuiState::default();
    // The relay's role list has come (the editor waits for it before it draws the form).
    state.chat.chat_roles = vec![crate::relay::storage::RoleDef {
        id: "verified".into(),
        label: "Verified".into(),
        color: "#4FC3F7".into(),
        trust_level: 1,
        built_in: true,
        ..Default::default()
    }];
    assert!(state.chat.new_role_draft.id.is_empty(), "the add-a-role form starts with no id");
    // Two frames: the grid sizes its columns from the frame before.
    frame(&ctx, Vec::new(), |ui| draw_roles_admin(ui, &theme, &mut state));
    let out = frame(&ctx, Vec::new(), |ui| draw_roles_admin(ui, &theme, &mut state));
    let create = find_text_in_shapes(&out.shapes, t("server_settings.page.create"))
        .unwrap_or_else(|| panic!("the form's Create is drawn; drawn: {:?}", texts(&out)))
        .rect
        .center();
    let m = egui::Modifiers::default();
    for event in [
        egui::Event::PointerMoved(create),
        egui::Event::PointerButton { pos: create, button: egui::PointerButton::Primary, pressed: true, modifiers: m },
        egui::Event::PointerButton { pos: create, button: egui::PointerButton::Primary, pressed: false, modifiers: m },
    ] {
        frame(&ctx, vec![event], |ui| draw_roles_admin(ui, &theme, &mut state));
    }
    assert_eq!(state.servers.server_settings_status, StatusLine::problem(t("server_settings.page.status_role_invalid")));
}

/// THE BANNER IS DRAWN IN THE KIND ITS LINE CARRIES, WHATEVER THE WORDS SAY: a problem in the
/// danger colour and never the success one, a done line the other way round, even one that starts
/// "Error" (the old banner read that word, and no line the page writes starts with it).
///
/// Seen red 2026-12-15 with the banner's kind put back to the old test of the words: "a problem is
/// drawn in its kind's colour (\"Not connected, can't save.\")", its border the success green.
#[test]
fn the_banner_draws_the_kind_its_line_carries() {
    let (ctx, theme) = page();
    let cases = [
        (StatusLine::problem("Not connected, can't save."), theme.danger(), theme.success(), "a problem"),
        (StatusLine::done("Error 404 is this channel's name, and it was created."), theme.success(), theme.danger(), "a done line"),
    ];
    for (line, drawn, never, what) in cases {
        let out = frame(&ctx, Vec::new(), |ui| draw_status_banner(ui, &theme, &line));
        let strokes = rect_strokes(&out);
        assert!(strokes.contains(&drawn), "{what} is drawn in its kind's colour ({:?}): {strokes:?}", line.text);
        assert!(!strokes.contains(&never), "{what} is not drawn in the other kind's colour ({:?}): {strokes:?}", line.text);
    }
}
