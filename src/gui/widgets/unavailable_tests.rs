// Child of widgets/unavailable.rs (#[path]): the greyed control that opens to say why. Drawn
// headless (no GPU); what was drawn is read back from egui's last pass (`read_response`) and the
// frame's painted text, never from what the code meant to draw.

use super::*;
use crate::gui::theme::load_theme;

const REASON: &str = "The 3D world is not on phones yet.";
const SIZE: Vec2 = egui::vec2(400.0, 600.0);

/// The phone preview for this thread while it lives, off again when dropped.
struct Preview;
impl Drop for Preview {
    fn drop(&mut self) {
        humanity_core::platform::device::set_phone_preview_here(None);
    }
}

fn app(phone: bool) -> (egui::Context, Theme, Preview) {
    humanity_core::platform::device::set_phone_preview_here(Some(phone));
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    (ctx, theme, Preview)
}

/// One frame with the control alone in a panel; the text it painted.
fn frame(ctx: &egui::Context, theme: &Theme, events: Vec<egui::Event>) -> Vec<String> {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SIZE)), events, ..Default::default() };
    let out = ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| {
            egui::CentralPanel::default().show(root, |ui| {
                show(ui, theme, "enter_world", "Enter World", REASON, theme.font_size_heading, Look::Button);
            });
        });
    });
    let mut texts = Vec::new();
    fn visit(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, out)),
            _ => {}
        }
    }
    for clipped in &out.shapes {
        visit(&clipped.shape, &mut texts);
    }
    texts
}

fn rect(ctx: &egui::Context) -> Rect {
    ctx.read_response(id_of("enter_world")).expect("the control was drawn").rect
}

fn press(at: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }
}

/// Closed it shows its words only; the pointer over it opens it, the reason under the words; the
/// pointer leaving closes it again.
#[test]
fn the_pointer_over_it_opens_it_to_say_why() {
    let (ctx, theme, _p) = app(false);
    let texts = frame(&ctx, &theme, vec![]);
    assert!(texts.iter().any(|t| t == "Enter World"), "its words show: {texts:?}");
    assert!(!texts.iter().any(|t| t == REASON), "closed, the reason is not written: {texts:?}");
    let closed = rect(&ctx);

    frame(&ctx, &theme, vec![egui::Event::PointerMoved(closed.center())]);
    let texts = frame(&ctx, &theme, vec![]);
    assert!(texts.iter().any(|t| t == REASON), "the pointer over it writes the reason: {texts:?}");
    frame(&ctx, &theme, vec![]); // egui reports a widget's place a pass late
    assert!(rect(&ctx).height() > closed.height(), "open, it is taller: {:?} then {:?}", closed, rect(&ctx));

    frame(&ctx, &theme, vec![egui::Event::PointerMoved(egui::pos2(SIZE.x - 2.0, SIZE.y - 2.0))]);
    let texts = frame(&ctx, &theme, vec![]);
    assert!(!texts.iter().any(|t| t == REASON), "the pointer gone, it closes: {texts:?}");
}

/// A tap (or a click) keeps it open after the finger lifts and the pointer goes, until the next one.
#[test]
fn a_tap_keeps_it_open_until_the_next() {
    let (ctx, theme, _p) = app(true);
    frame(&ctx, &theme, vec![]);
    let at = rect(&ctx).center();
    let away = egui::pos2(SIZE.x - 2.0, SIZE.y - 2.0);
    frame(&ctx, &theme, vec![egui::Event::PointerMoved(at), press(at, true)]);
    frame(&ctx, &theme, vec![press(at, false), egui::Event::PointerGone]);
    frame(&ctx, &theme, vec![egui::Event::PointerMoved(away)]);
    let texts = frame(&ctx, &theme, vec![]);
    assert!(texts.iter().any(|t| t == REASON), "after the tap it stays open: {texts:?}");

    let at = rect(&ctx).min + egui::vec2(10.0, 10.0);
    frame(&ctx, &theme, vec![egui::Event::PointerMoved(at), press(at, true)]);
    frame(&ctx, &theme, vec![press(at, false), egui::Event::PointerGone]);
    // The finger was over it on the frame it lifted, which keeps it open one frame more.
    frame(&ctx, &theme, vec![]);
    let texts = frame(&ctx, &theme, vec![]);
    assert!(!texts.iter().any(|t| t == REASON), "a second tap closes it: {texts:?}");
}

/// The keyboard on it opens it (Tab reaches it like any button).
#[test]
fn the_keyboard_on_it_opens_it() {
    let (ctx, theme, _p) = app(false);
    frame(&ctx, &theme, vec![]);
    ctx.memory_mut(|m| m.request_focus(id_of("enter_world")));
    frame(&ctx, &theme, vec![]);
    let texts = frame(&ctx, &theme, vec![]);
    assert!(texts.iter().any(|t| t == REASON), "focused, the reason is written: {texts:?}");
}

/// On a phone, closed, it is at least a finger tall (the theme's touch target).
#[test]
fn on_a_phone_it_is_a_finger_tall() {
    let (ctx, theme, _p) = app(true);
    frame(&ctx, &theme, vec![]);
    assert!(rect(&ctx).height() >= theme.touch_target, "{} under the touch target {}", rect(&ctx).height(), theme.touch_target);
}
