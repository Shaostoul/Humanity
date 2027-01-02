//! The app's text box, kept as it was through egui 0.37 (the egui 0.31 to 0.38 upgrade,
//! 2026-12-07).
//!
//! WHY. egui 0.37 styles a text box from a widget theme, and its own theme pads the box like a
//! button (`Spacing::button_padding`: 8 by 3 points in our theme, where the box had 4 by 2) and
//! makes it at least as tall as a control (`Spacing::interact_size`: 44 points on a phone). That
//! moved every page's text boxes at once: on a phone the chat's input bar grew 20 points, past the
//! tenth of the screen it is allowed (chat/phone_layout_tests.rs), and the showroom's picker no
//! longer fit the operator's screen (showroom_tests.rs). An upgrade is not the place to change how
//! every text box looks, so this theme hands egui the text box of before; whether to take egui's
//! new one (its boxes line up with the buttons beside them) is a choice left open.
//!
//! WHAT. egui's own text box style with three changes: the margin egui's `TextEdit::margin(4 x 2)`
//! makes (the stroke inside it, and a hovered box's expansion given back by egui's outer margin,
//! so a box keeps its size as it is hovered and focused), and no least height (a phone's boxes take
//! the touch target's height from `widgets::touch` where they need it, as before), and, while one types
//! in it, an edge in the accent, as on the website: egui takes the ink of selected words for that edge,
//! which is black here, so the box lost its edge the moment one clicked into it (2027-01-02). Everything
//! else (fill, stroke, the text's font and colour) is egui's own.
//!
//! egui's widget themes are behind its `experimental` feature (Cargo.toml); the vendored copy pins
//! the API (vendor/README.md).

use egui::theme::{DefaultStyle, StyleProvider};
use egui::widget_style::{StyleArgs, TextEditStyle};

/// A text box's margin before egui 0.37 (egui's `TextEdit` default then).
const MARGIN: egui::Margin = egui::Margin::symmetric(4, 2);

/// egui's text box style, with the margin and height of before.
struct TextBox;

impl StyleProvider<TextEditStyle> for TextBox {
    fn style(&mut self, args: &StyleArgs<'_>) -> TextEditStyle {
        let mut style = <DefaultStyle as StyleProvider<TextEditStyle>>::style(&mut DefaultStyle, args);
        let frame = &mut style.atom_layout.frame;
        let selected = &args.style.visuals.selection;
        if frame.stroke == selected.stroke {
            frame.stroke.color = selected.bg_fill;
        }
        frame.inner_margin = MARGIN - egui::Margin::from(frame.stroke.width) - frame.outer_margin;
        style.atom_layout.min_size = egui::Vec2::ZERO;
        style
    }
}

/// Give `ctx` the app's text box (the theme does, `Theme::apply_to_egui`). Once is enough for a
/// context; again changes nothing.
pub fn install(ctx: &egui::Context) {
    ctx.add_widget_theme::<TextEditStyle>(TextBox);
}

#[cfg(test)]
mod tests {
    /// THE BOX ONE TYPES IN HAS AN EDGE ONE CAN SEE: the accent, and the quiet edge of every box when one does not.
    #[test]
    fn the_box_one_types_in_keeps_its_edge() {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut text = String::from("Aurora");
        let mut edge = |typing: bool| {
            let mut colour = None;
            for _ in 0..3 {
                let mut place = egui::Rect::NOTHING;
                let out = ctx.run_ui(Default::default(), |ui| {
                    let box_ = egui::TextEdit::singleline(&mut text).show(ui).response;
                    place = box_.rect;
                    if typing { box_.request_focus() } else { box_.surrender_focus() }
                });
                colour = out.shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.stroke.width > 0.0 && place.expand(1.0).contains_rect(r.rect) => Some(r.stroke.color),
                    _ => None,
                });
            }
            colour
        };
        assert_eq!(edge(true), Some(theme.accent()), "while one types");
        let quiet = edge(false).expect("a box has an edge");
        assert!(quiet != theme.accent() && quiet != theme.bg_primary(), "and at rest: {quiet:?}");
    }

    /// A TEXT BOX KEEPS ITS SIZE: one line of body text in the theme's text box stands its row
    /// height and the 2-point margin above and below, as before egui 0.37.
    #[test]
    fn a_text_box_keeps_its_size() {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut text = String::from("Aurora");
        let mut height = 0.0;
        let mut row = 0.0;
        for _ in 0..3 {
            let _ = ctx.run_ui(Default::default(), |ui| {
                let out = egui::TextEdit::singleline(&mut text).show(ui);
                height = out.response.rect.height();
                row = ui.fonts_mut(|f| f.row_height(&egui::TextStyle::Body.resolve(ui.style())));
            });
        }
        assert!((height - (row + 4.0)).abs() < 0.51, "a one-line box is its row ({row}) and 2 points above and below: {height}");
    }
}
