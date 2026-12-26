//! A row that says how something stands (2026-12-25, Server settings: what needs somebody, and Security): its
//! picture, its name, what holds now in plain words, and the one button that goes there or sets it. The button is
//! at the row's end, or under the words where there is no room beside them; what is set right in the row (a choice
//! of a few) stands under the words. Rows stand on the two blues in turn, so each is its own to the eye.

use egui::{Color32, Rect, RichText, Ui, Vec2};

use super::{finder, icons, Button};
use crate::gui::theme::Theme;

/// The narrowest a row has its button beside the words, in letters of the body text.
const BESIDE: f32 = 26.0;

/// One sentence for all of it, over the rows: in the headings' size, behind its picture, and beside that when it takes
/// a second line. For the caller's `horizontal_top`.
pub fn sentence(ui: &mut Ui, theme: &Theme, icon: &str, ink: Color32, words: &str) {
    let line = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_heading)));
    let (at, _) = ui.allocate_exact_size(Vec2::splat(line), egui::Sense::hover());
    if let Some(picture) = icons::named(icon) {
        picture.paint(ui.painter(), at.shrink(line * 0.05), ink);
    }
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_heading).color(ink)).wrap());
}

pub struct SaidRow<'a> {
    /// A file in data/gui/icons, and its colour.
    pub icon: &'a str,
    pub ink: Color32,
    pub name: &'a str,
    /// What holds now.
    pub now: &'a str,
    pub now_ink: Color32,
    /// It wants a look: a bar in the icon's colour at its left edge. Its words say so too.
    pub edge: bool,
    /// Whether it stands on the second of the two grounds.
    pub second: bool,
    /// The button's words, and the key of its hint.
    pub button: Option<(&'a str, &'static str)>,
}

impl SaidRow<'_> {
    /// Draw it, with `under` below its words; true when its button was pressed.
    pub fn show(&self, ui: &mut Ui, theme: &Theme, under: impl FnOnce(&mut Ui)) -> bool {
        let ground = if self.second { theme.list_row_alt_bg() } else { theme.list_row_bg() };
        let beside = ui.available_width() >= theme.font_size_body * BESIDE;
        let press = |ui: &mut Ui| self.button.is_some_and(|(words, hint)| Button::secondary(words).hint(hint).show(ui, theme));
        let pressed = std::cell::Cell::new(false);
        let row = egui::Frame::NONE.fill(ground).inner_margin(theme.spacing_md).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let side = theme.font_size_title;
                let (at, _) = ui.allocate_exact_size(Vec2::splat(side), egui::Sense::hover());
                if let Some(picture) = icons::named(self.icon) {
                    picture.paint(ui.painter(), Rect::from_center_size(at.center(), Vec2::splat(side)), self.ink);
                }
                ui.add_space(theme.spacing_sm);
                let says = |ui: &mut Ui| {
                    ui.vertical(|ui| {
                        let name = ui.add(egui::Label::new(RichText::new(self.name).size(theme.font_size_body).color(theme.text_strong())).wrap());
                        finder::note(ui, self.name, name.rect);
                        ui.add(egui::Label::new(RichText::new(self.now).size(theme.font_size_body).color(self.now_ink)).wrap());
                        under(ui);
                        if !beside {
                            pressed.set(press(ui));
                        }
                    });
                };
                if !beside || self.button.is_none() {
                    says(ui);
                    return;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pressed.set(press(ui));
                    ui.add_space(theme.spacing_md);
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min), says);
                });
            });
        });
        if self.edge {
            let at = row.response.rect;
            ui.painter().rect_filled(at.with_max_x(at.left() + theme.spacing_xs), 0.0, self.ink);
        }
        pressed.get()
    }
}
