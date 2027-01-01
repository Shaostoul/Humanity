//! THE LOOK EDITOR'S SECTION NAMES AND SLIDERS (2026-12-29). The operator, with the editor in half a screen: "Section
//! labels need to stand out more. We need to make the character editor fit properly on a half-screen", and of its
//! sliders, four lines each: "Do you see how messy the GUI elements are?" Every slider is the same two lines at every
//! width: its name with its number at the right, then the track between the words of its two ends, all tracks as long.

use std::ops::RangeInclusive;

use egui::{Align, Label, Layout, RichText, Ui};

use humanity_core::i18n::{fill, t_dyn};

use super::typed;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, hint::Hint};

/// The share of a row that the word at each end of a track has.
const END: f32 = 0.2;

/// A section's name, on a bar across the column.
pub(super) fn section(ui: &mut Ui, theme: &Theme, words: &str) -> egui::Response {
    ui.add_space(theme.spacing_md);
    let bar = egui::Frame::NONE.fill(theme.accent().linear_multiply(0.35)).corner_radius(theme.border_radius).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.add(Label::new(RichText::new(words).size(theme.font_size_body * 1.15).strong().color(theme.text_primary())).selectable(false));
    });
    ui.add_space(theme.spacing_xs);
    bar.response
}

/// The name of a part of a section.
pub(super) fn part(ui: &mut Ui, theme: &Theme, words: &str) -> egui::Response {
    ui.add_space(theme.spacing_sm);
    ui.add(Label::new(RichText::new(words).strong().color(theme.accent())).selectable(false))
}

/// A row of colors to click, the one worn with a ring: the one clicked. Linear, as a look has them. `of`: skin, hair or eyes, whose words
/// they have; each has a name for whoever hears the page instead of seeing it, and says whether it is the one worn.
pub(super) fn swatches(ui: &mut Ui, theme: &Theme, colors: &[[f32; 3]], worn: [f32; 3], of: &str) -> Option<[f32; 3]> {
    let (hint_key, name_key) = (format!("characters.real_{of}_hint"), format!("characters.real_{of}_name"));
    let side = theme.font_size_body * 1.4;
    let same = |c: [f32; 3]| c.iter().zip(worn).all(|(a, b)| (a - b).abs() < 2.0e-3);
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::splat(theme.spacing_xs);
        for (k, &c) in colors.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(egui::Vec2::splat(side), egui::Sense::click());
            let resp = resp.hint_dyn(&hint_key);
            resp.widget_info(|| {
                let name = fill(t_dyn(&name_key), &[("n", &(k + 1)), ("all", &colors.len())]);
                egui::WidgetInfo::selected(egui::Role::Button, true, same(c), name)
            });
            let ring = if same(c) || resp.hovered() || resp.has_focus() { theme.accent() } else { theme.border() };
            ui.painter().rect(rect, theme.border_radius, egui::Rgba::from_rgb(c[0], c[1], c[2]), egui::Stroke::new(if same(c) { 3.0_f32 } else { 1.0_f32 }, ring), egui::StrokeKind::Inside);
            if resp.clicked() {
                clicked = Some(c);
            }
        }
    });
    clicked
}

/// What a row asks for: its number, then its track.
pub(super) enum Piece {
    Number,
    Track,
}

/// One slider of the look: its name and its number, then its track between the words of its ends (empty: none).
/// `draw` puts each piece in and says whether it changed the value.
pub(super) fn row(ui: &mut Ui, theme: &Theme, name: &str, hint_key: &str, ends: (&str, &str), mut draw: impl FnMut(&mut Ui, Piece) -> bool) -> bool {
    let mut changed = false;
    let tall = ui.spacing().interact_size.y;
    let small = |words: &str| Label::new(RichText::new(words).size(theme.font_size_small).color(theme.text_muted())).selectable(false).truncate();
    widgets::hint::with_name(ui, name, |ui| {
        ui.horizontal(|ui| {
            let room = (ui.available_width() - typed::WIDTH).max(tall);
            ui.allocate_ui_with_layout(egui::vec2(room, tall), Layout::left_to_right(Align::Center), |ui| {
                ui.set_min_width(room);
                ui.add(Label::new(RichText::new(name).color(theme.text_primary())).selectable(false).truncate()).hint_dyn(hint_key);
            });
            changed |= draw(ui, Piece::Number);
        });
        ui.horizontal(|ui| {
            let (all, gap) = (ui.available_width(), ui.spacing().item_spacing.x);
            let end = if ends == ("", "") { 0.0 } else { all * END };
            let word = |ui: &mut Ui, words: &str, side: Layout| {
                if end > 0.0 {
                    ui.allocate_ui_with_layout(egui::vec2(end, tall), side, |ui| {
                        ui.set_min_width(end);
                        ui.add(small(words));
                    });
                }
            };
            word(ui, ends.0, Layout::right_to_left(Align::Center));
            ui.spacing_mut().slider_width = (all - 2.0 * (end + gap)).max(tall);
            changed |= draw(ui, Piece::Track);
            word(ui, ends.1, Layout::left_to_right(Align::Center));
        });
    });
    ui.add_space(theme.spacing_xs);
    changed
}

/// A row for a slider that a tape measure has a size for, `size` being what it reads and its number's hint. What was typed there is the
/// second of the pair.
#[allow(clippy::too_many_arguments)]
pub(super) fn sized(ui: &mut Ui, theme: &Theme, name: &str, hint_key: &str, ends: (&str, &str), v: &mut f32, range: RangeInclusive<f32>, size: (&str, &str)) -> (bool, Option<String>) {
    let mut typed_there = None;
    let changed = row(ui, theme, name, hint_key, ends, |ui, piece| match piece {
        Piece::Number => {
            let (changed, text) = typed::size(ui, v, range.clone(), size.0, size.1);
            typed_there = text;
            changed
        }
        Piece::Track => widgets::slider(ui, theme, egui::Slider::new(&mut *v, range.clone()).show_value(false)).hint_dyn(hint_key).changed(),
    });
    (changed, typed_there)
}

/// A row for a plain value: `middle` is what its number reads as 0, `per` how much one of the number is worth.
#[allow(clippy::too_many_arguments)]
pub(super) fn slider(ui: &mut Ui, theme: &Theme, name: &str, hint_key: &str, ends: (&str, &str), v: &mut f32, range: RangeInclusive<f32>, number: (f32, f32, &str)) -> bool {
    row(ui, theme, name, hint_key, ends, |ui, piece| match piece {
        Piece::Number => typed::number(ui, v, range.clone(), number.0, number.1, number.2),
        Piece::Track => widgets::slider(ui, theme, egui::Slider::new(&mut *v, range.clone()).show_value(false)).hint_dyn(hint_key).changed(),
    })
}
