//! A PAGE WITH NOTHING IN IT YET (2027-01-01): one picture, two sentences (what the page is good for, and that nothing is
//! there) and one thing a person can do about it now. A newcomer pressed Market, Votes and Watch and met a gray line on
//! an empty screen. Never made-up entries that look like real people's.
//!
//! The pictures are `data/gui/pictures/page_<name>.svg`, 640 by 300, which the website shows too
//! (`web/shared/empty-page.js`, `.hos-empty` in theme.css).

use super::drawing::{self, Fit};
use super::Button;
use crate::gui::theme::Theme;
use egui::{Align, RichText, Ui, Vec2};

/// How wide the picture is at most, in lines of body text, and how high for its width.
const WIDE: f32 = 30.0;
const TALL: f32 = 300.0 / 640.0;

/// The page's picture (`data/gui/pictures/<picture>.svg`), its two sentences, and the one button: its words and the key
/// of its hint. None where a person can do nothing here yet; the caller then says why. True when it was pressed.
pub fn show(ui: &mut Ui, theme: &Theme, picture: &str, words: &str, button: Option<(&str, &'static str)>) -> bool {
    let wide = ui.available_width().min(theme.font_size_body * WIDE);
    let mut pressed = false;
    ui.add_space(theme.spacing_lg);
    ui.with_layout(egui::Layout::top_down(Align::Center), |ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(wide, wide * TALL), egui::Sense::hover());
        if ui.is_rect_visible(rect) {
            ui.painter().add(drawing::shape(ui.ctx(), rect, picture, Fit::Stand));
        }
        ui.add_space(theme.spacing_md);
        ui.scope(|ui| {
            ui.set_max_width(wide);
            ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
        });
        if let Some((says, hint)) = button {
            ui.add_space(theme.spacing_md);
            pressed = Button::primary(says).hint(hint).show(ui, theme);
        }
    });
    ui.add_space(theme.spacing_lg);
    pressed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::screen_surface::find_text_in_shapes;
    use humanity_core::i18n::t;

    /// Every picture a page asks for is in the folder and can be drawn, and nothing is past a phone's edge.
    #[test]
    fn a_picture_two_sentences_and_a_button() {
        for name in ["page_market", "page_votes", "page_watch", "page_music"] {
            let ctx = egui::Context::default();
            assert!(drawing::drawn(&ctx, name, Vec2::new(320.0, 150.0)).is_some(), "{name}");
        }
        for width in [380.0_f32, 1200.0] {
            let ctx = crate::gui::headless::context();
            let theme = crate::gui::theme::load_theme();
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(width, 800.0))), ..Default::default() };
            let (words, says) = (t("votes.empty_words"), t("votes.new_proposal"));
            let out = ctx.run_ui(input, |ui| {
                show(ui, &theme, "page_votes", words, Some((says, "votes.toggle_form_hint")));
            });
            let said = find_text_in_shapes(&out.shapes, words).expect("its words").rect;
            let pressed = find_text_in_shapes(&out.shapes, says).expect("its button").rect;
            assert!(said.left() >= 0.0 && said.right() <= width, "{width}: {said:?}");
            assert!(pressed.top() > said.bottom(), "the button is under the words");
            assert!((pressed.center().x - width / 2.0).abs() < 12.0, "{width}: in the middle: {pressed:?}");
        }
    }
}
