//! What a control does under the pointer, as a frame hands it to the painter.

use super::*;
use crate::gui::widgets::{self, Button};
use egui::{pos2, vec2, Event, FullOutput, PointerButton, Pos2, Ui};

const SCREEN: Rect = Rect::from_min_max(Pos2::ZERO, pos2(800.0, 600.0));

fn context(change: impl Fn(&mut Theme)) -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let mut theme = Theme::as_shipped().clone();
    change(&mut theme);
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

/// The frame drawn with the pointer at `at`, held down when `down`.
fn frame(ctx: &egui::Context, at: Pos2, down: bool, draw: &dyn Fn(&mut Ui)) -> FullOutput {
    let pass = |events: Vec<Event>| ctx.run_pass(egui::RawInput { screen_rect: Some(SCREEN), events, ..Default::default() }, |ctx| ctx.root_ui(|root| draw(root)));
    pass(Vec::new());
    pass(vec![Event::PointerMoved(at)]);
    pass(vec![Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: down, modifiers: Default::default() }]);
    pass(Vec::new())
}

/// The places of the glows, and those of the boxes filled with `shade`, among what was drawn.
fn found(out: &FullOutput, shade: Color32) -> (Vec<usize>, Vec<usize>) {
    let places = |of: &dyn Fn(&Shape) -> bool| out.shapes.iter().enumerate().filter(|(_, s)| of(&s.shape)).map(|(i, _)| i).collect();
    (places(&|s| matches!(s, Shape::Mesh(_))), places(&|s| matches!(s, Shape::Rect(r) if r.fill == shade)))
}

fn words_at(out: &FullOutput, words: &str) -> (usize, Rect) {
    out.shapes
        .iter()
        .enumerate()
        .find_map(|(i, s)| match &s.shape {
            Shape::Text(t) if t.galley.text() == words => Some((i, t.visual_bounding_rect())),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{words:?} is drawn"))
}

fn two(theme: &Theme) -> impl Fn(&mut Ui) + '_ {
    move |ui| {
        ui.add_space(40.0);
        ui.horizontal(|ui| {
            ui.add_space(40.0);
            Button::secondary("One").show(ui, theme);
            ui.add_space(40.0);
            Button::primary("Two").show(ui, theme);
        });
    }
}

/// THE GLOW LIES ROUND THE BUTTON POINTED AT AND UNDER IT, as wide as asked, and nowhere else; THE SHADE LIES
/// OVER ITS FILL AND UNDER ITS WORDS, and only while it is held down. The button stays where it is.
#[test]
fn the_button_under_the_pointer_glows_and_a_press_is_seen() {
    let (ctx, theme) = context(|t| (t.hover_glow, t.hover_glow_color) = (8.0, (0.0, 1.0, 0.0, 1.0)));
    let (draw, shade) = (two(&theme), Theme::c32(&theme.pressed_fill));
    let away = frame(&ctx, SCREEN.right_bottom(), false, &draw);
    assert_eq!(found(&away, shade), (Vec::new(), Vec::new()), "nothing is pointed at");
    for words in ["One", "Two"] {
        let (_, at) = words_at(&away, words);
        let over = frame(&ctx, at.center(), false, &draw);
        let (glows, shades) = found(&over, shade);
        let (own, still) = words_at(&over, words);
        assert_eq!((glows.len(), shades.len()), (1, 0), "{words}: one glow, no press");
        assert_eq!(still, at, "{words} stays where it was");
        assert!(glows[0] < own, "{words}: under the button");
        let boxes: Vec<Rect> = over.shapes.iter().filter_map(|s| if let Shape::Rect(r) = &s.shape { r.rect.contains_rect(at).then_some(r.rect) } else { None }).collect();
        let button = boxes.iter().copied().min_by(|a, b| a.area().total_cmp(&b.area())).expect("the button's own box");
        let Shape::Mesh(glow) = &over.shapes[glows[0]].shape else { unreachable!() };
        let reach = glow.calc_bounds();
        assert!((reach.left() - (button.left() - 8.0)).abs() < 1.1 && (reach.bottom() - (button.bottom() + 8.0)).abs() < 1.1, "{words}: {reach:?} round {button:?}");
        assert!(glow.is_valid());

        let down = frame(&ctx, at.center(), true, &draw);
        let (glows, shades) = found(&down, shade);
        assert_eq!((glows.len(), shades.len()), (1, 1), "{words}: held down");
        let own = words_at(&down, words).0;
        let fill = down.shapes.iter().position(|s| matches!(&s.shape, Shape::Rect(r) if r.fill != Color32::TRANSPARENT && (r.rect.min - button.min).length() < 1.1)).expect("its fill");
        assert!(fill < shades[0] && shades[0] < own, "{words}: over the fill ({fill}), under the words ({own}): {}", shades[0]);
        frame(&ctx, SCREEN.right_bottom(), false, &draw);
    }
}

/// ONLY A CONTROL THAT CAN BE PRESSED ANSWERS: not one that is off, not the words beside it, a slider, a text
/// field, a page that takes a click, nor Back to the start, which is drawn as the app comes.
#[test]
fn what_cannot_be_pressed_does_not_answer() {
    let (ctx, theme) = context(|t| t.hover_glow = 8.0);
    let shade = Theme::c32(&theme.pressed_fill);
    let (value, words) = (std::cell::Cell::new(0.5_f32), std::cell::RefCell::new("Typed".to_string()));
    let places = std::cell::RefCell::new(Vec::<(&str, Rect)>::new());
    let draw = |ui: &mut Ui| {
        let mut at = Vec::new();
        ui.add_space(40.0);
        let before = |ui: &Ui| ui.cursor().min;
        let start = before(ui);
        Button::secondary("Not now").disabled(true).show(ui, &theme);
        at.push(("a button that is off", Rect::from_min_size(start, vec2(30.0, 16.0))));
        at.push(("a label", ui.label("Words").rect));
        let mut v = value.get();
        at.push(("a slider", widgets::slider(ui, &theme, egui::Slider::new(&mut v, 0.0..=1.0).show_value(false)).rect));
        value.set(v);
        at.push(("a text field", ui.text_edit_singleline(&mut *words.borrow_mut()).rect));
        let start = before(ui);
        Button::secondary("Way back").as_shipped().show(ui, &theme);
        at.push(("the way back", Rect::from_min_size(start, vec2(30.0, 16.0))));
        let page = ui.allocate_response(vec2(600.0, 300.0), egui::Sense::click()).rect;
        ui.painter().rect_filled(page, 0.0, theme.bg_card());
        at.push(("a page", page));
        *places.borrow_mut() = at;
    };
    frame(&ctx, SCREEN.right_bottom(), false, &draw);
    let all = places.borrow().clone();
    for (what, at) in all {
        let out = frame(&ctx, at.center(), true, &draw);
        assert_eq!(found(&out, shade), (Vec::new(), Vec::new()), "{what} is left as it is");
        frame(&ctx, SCREEN.right_bottom(), false, &draw);
    }
}

/// A SAMPLE IS DRAWN AS POINTED AT OR PRESSED wherever the pointer is; WITH NOTHING TO DRAW NOTHING IS LOOKED
/// FOR; and the app's own look shades a press and glows for nobody.
#[test]
fn a_sample_is_posed_and_the_apps_own_look_only_shades() {
    let (ctx, theme) = context(|_| {});
    let shade = Theme::c32(&theme.pressed_fill);
    let draw = |ui: &mut Ui| {
        Button::secondary("Pointed").posed(Pose::Pointed).show(ui, &theme);
        Button::secondary("Pressed").posed(Pose::Pressed).show(ui, &theme);
    };
    let out = frame(&ctx, SCREEN.right_bottom(), false, &draw);
    let (glows, shades) = found(&out, shade);
    assert_eq!((glows.len(), shades.len()), (0, 1), "the app comes with a shade and no glow");
    assert!(words_at(&out, "Pointed").0 < shades[0] && shades[0] < words_at(&out, "Pressed").0);
    let outlined = out.shapes.iter().filter(|s| matches!(&s.shape, Shape::Rect(r) if r.stroke == theme.hover_stroke())).count();
    assert_eq!(outlined, 2, "both have the outline of what is pointed at");
    let mut none = theme.clone();
    none.pressed_fill.3 = 0.0;
    assert_eq!(Pointed::of(&none), None);
    none.hover_glow = 500.0;
    assert_eq!(Pointed::of(&none).map(|p| p.glow), Some(16.0), "a glow has an end, whatever a file says");
}

/// A PLAIN BUTTON IS AS FILLED, AND ONE THAT IS OFF AS SOLID, AS CHOSEN.
#[test]
fn a_plain_button_fills_and_one_that_is_off_fades_as_chosen() {
    let of = |fill: f32, solid: f32| {
        let (ctx, theme) = context(|t| (t.button_fill, t.off_solid) = (fill, solid));
        let draw = |ui: &mut Ui| {
            Button::secondary("Plain").show(ui, &theme);
            Button::secondary("Off").disabled(true).show(ui, &theme);
        };
        let out = frame(&ctx, SCREEN.right_bottom(), false, &draw);
        // How solid its letters are, of 255.
        let words = |said: &str| {
            let Shape::Text(t) = &out.shapes[words_at(&out, said).0].shape else { unreachable!() };
            t.galley.rows.iter().flat_map(|r| r.visuals.mesh.vertices.iter().map(|v| v.color.a())).max()
        };
        let filled = out.shapes.iter().any(|s| matches!(&s.shape, Shape::Rect(r) if r.fill == theme.bg_tertiary()));
        (filled, words("Plain"), words("Off"))
    };
    assert_eq!(of(1.0, 0.5), (true, Some(255), Some(128)));
    assert_eq!(of(0.0, 0.3), (false, Some(255), Some(77)));
}
