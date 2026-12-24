//! The rows the Theme page's parts are made of: a colour with its name, a slider with its value, and the
//! cards round them.
//!
//! Each takes a look copied from the theme first ([`Look`]), because the row holds one of the theme's
//! own values open for writing while it draws.

use egui::color_picker::{color_edit_button_hsva, Alpha};
use egui::ecolor::Hsva;
use egui::{Color32, CornerRadius, RichText, Stroke, Vec2};

use crate::gui::theme::ready::{self, ReadyMade};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, hint, Button, Hint};

/// A colour as the theme keeps it: red, green, blue and how solid, each 0 to 1.
pub type Rgba = (f32, f32, f32, f32);

/// How small and how large the theme's value `name` may be (data/gui/looks/ranges.json): its slider's ends.
pub fn size(name: &str) -> std::ops::RangeInclusive<f32> {
    ready::range(name).unwrap_or(0.0..=100.0)
}

/// The name of a group of rows.
pub fn heading(ui: &mut egui::Ui, theme: &Theme, words: &str) {
    ui.label(RichText::new(words).size(theme.font_size_body).strong().color(theme.text_primary()));
    ui.add_space(theme.spacing_xs);
}

/// What a row needs of the theme to draw itself.
#[derive(Clone, Copy)]
pub struct Look {
    card: Color32,
    card_edge: Color32,
    card_radius: f32,
    card_padding: f32,
    words: Color32,
    names: Color32,
    notes: Color32,
    body: f32,
    small: f32,
    gap: f32,
    track: Color32,
    track_height: f32,
    knob: f32,
    accent: Color32,
    accent_hover: Color32,
}

impl Look {
    pub fn of(theme: &Theme) -> Self {
        Look {
            card: theme.bg_card(),
            card_edge: theme.border(),
            card_radius: theme.border_radius,
            card_padding: theme.card_padding,
            words: theme.text_primary(),
            names: theme.text_secondary(),
            notes: theme.text_muted(),
            body: theme.font_size_body,
            small: theme.font_size_small,
            gap: theme.spacing_sm,
            track: theme.slider_track(),
            track_height: theme.slider_track_height,
            knob: theme.slider_thumb_radius,
            accent: theme.accent(),
            accent_hover: theme.accent_hover(),
        }
    }

    /// A card with its name in bold and, under it, a line on what it holds ("" for none).
    pub fn card(&self, ui: &mut egui::Ui, title: &str, note: &str, contents: impl FnOnce(&mut egui::Ui)) {
        egui::Frame::NONE
            .fill(self.card)
            .corner_radius(CornerRadius::same(self.card_radius as u8))
            .inner_margin(self.card_padding)
            .stroke(Stroke::new(1.0_f32, self.card_edge))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(title).size(self.body).strong().color(self.words));
                self.note(ui, note);
                ui.add_space(self.gap);
                contents(ui);
            });
        ui.add_space(self.gap);
    }

    /// A line in small, quiet words ("" draws nothing).
    pub fn note(&self, ui: &mut egui::Ui, words: &str) {
        if !words.is_empty() {
            ui.add(egui::Label::new(RichText::new(words).size(self.small).color(self.notes)).wrap());
        }
    }

    /// Something a person should know about what they chose, in the words and colour of a warning.
    pub fn warn(&self, ui: &mut egui::Ui, theme: &Theme, words: &str) {
        ui.add(egui::Label::new(RichText::new(words).size(self.small).color(theme.warning())).wrap());
    }

    /// A button for each ready-made look (gui/theme/ready.rs), lit while it is the one in use.
    pub fn ready_made<L: ReadyMade>(&self, ui: &mut egui::Ui, theme: &Theme, look: &mut L) {
        let ready = ready::all::<L>();
        ui.horizontal_wrapped(|ui| {
            for (name, made) in ready.iter() {
                if Button::secondary(name).hint("theme_page.icons.look.ready_hint").active(made == look).show(ui, theme) {
                    *look = made.clone();
                }
            }
        });
    }

    /// A card of colours in two columns, the first taking the odd one; one column on a phone. True when
    /// one was changed.
    pub fn colors<S: AsRef<str>>(&self, ui: &mut egui::Ui, title: &str, note: &str, rows: Vec<(S, &mut Rgba)>) -> bool {
        let mut changed = false;
        self.card(ui, title, note, |ui| {
            let half = rows.len().div_ceil(2);
            let mut left = rows;
            let mut right = left.split_off(half);
            widgets::columns_or_stacked(ui, 2, 260.0, |ui, column| {
                for (name, color) in if column == 0 { &mut left } else { &mut right } {
                    changed |= self.color(ui, name.as_ref(), color);
                }
            });
        });
        changed
    }

    /// One colour: its swatch, which opens the picker, then its name. The swatches come first so they
    /// stand in a line whatever the names' lengths. True when it was changed.
    pub fn color(&self, ui: &mut egui::Ui, name: &str, color: &mut Rgba) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            changed = self.swatch(ui, name, color);
            ui.add_space(self.gap);
            // Wrapping (BUG-432, 2026-11-29): a long name laid on one line ran past its column and widened
            // the whole page on a phone.
            ui.add(egui::Label::new(RichText::new(name).size(self.body).color(self.names)).wrap());
        });
        changed
    }

    /// The square of a colour, which opens the picker. True when another was picked.
    ///
    /// The picker is given the colour as the theme draws it (`Theme::c32`, the numbers of a colour code).
    /// Until 2026-12-23 it was given them as amounts of light, so every square was paler than its colour
    /// and a person picked one and got another (BUG-720).
    fn swatch(&self, ui: &mut egui::Ui, name: &str, color: &mut Rgba) -> bool {
        let byte = |v: f32| (v * 255.0).round() as u8;
        let now = [byte(color.0), byte(color.1), byte(color.2), byte(color.3)];
        // The place in the picker as it was left: black, white and grey have no hue to find it by.
        let place = ui.scope_id().with(("picked", name));
        let left: Option<([u8; 4], Hsva)> = ui.data(|d| d.get_temp(place));
        let mut hsva = left.filter(|(of, _)| *of == now).map_or_else(|| Hsva::from_srgba_unmultiplied(now), |(_, at)| at);
        let square = color_edit_button_hsva(ui, &mut hsva, Alpha::OnlyBlend).called(name);
        // A line round it, or a black square on a black card is not there to click.
        ui.painter().rect_stroke(square.rect, CornerRadius::same(2), Stroke::new(1.0_f32, self.track), egui::StrokeKind::Outside);
        // A hint waiting from `with_hint` goes on the square; any other says what clicking it does.
        let square = match hint::pending(ui) {
            Some(key) => square.hint(key),
            None => square.hint("theme_page.colors.swatch_hint"),
        };
        if square.changed() {
            let picked = hsva.to_srgba_unmultiplied();
            ui.data_mut(|d| d.insert_temp(place, (picked, hsva)));
            let share = |v: u8| f32::from(v) / 255.0;
            *color = (share(picked[0]), share(picked[1]), share(picked[2]), share(picked[3]));
        }
        square.changed()
    }

    /// A row of a name and its control, the names in a column of one width so the controls stand in a line:
    /// 170 points where there is room, less on a narrow window (BUG-432). The words' own response too.
    pub fn named<R>(&self, ui: &mut egui::Ui, name: &str, sense: egui::Sense, control: impl FnOnce(&mut egui::Ui) -> R) -> (egui::Response, R) {
        ui.horizontal(|ui| {
            let width = 170.0_f32.min(ui.available_width() * 0.45);
            let words = ui.allocate_ui_with_layout(Vec2::new(width, ui.spacing().interact_size.y), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_width(width);
                ui.set_max_width(width);
                ui.add(egui::Label::new(RichText::new(name).color(self.notes)).wrap().selectable(false).sense(sense))
            });
            (hint::apply_pending(ui, words.inner), control(ui))
        })
        .inner
    }

    /// A colour in a row of its own, its square under the sliders beside it. True when it was changed.
    pub fn named_color(&self, ui: &mut egui::Ui, name: &str, color: &mut Rgba) -> bool {
        self.named(ui, name, egui::Sense::hover(), |ui| self.swatch(ui, name, color)).1
    }

    /// A tick box in a row of its own; a click on its words flips it too. True when it was changed.
    pub fn switch(&self, ui: &mut egui::Ui, theme: &Theme, name: &str, on: &mut bool) -> bool {
        let before = *on;
        let (words, _) = self.named(ui, name, egui::Sense::CLICK, |ui| hint::with_name(ui, name, |ui| widgets::custom_checkbox(ui, theme, on))); // hint-exempt: it takes the one waiting from its caller (`with_hint`)
        if words.clicked() {
            *on = !*on;
        }
        *on != before
    }

    /// One size: its name, a slider and the value. True when it was changed.
    pub fn slider(&self, ui: &mut egui::Ui, name: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
        let fine = *range.end() <= 4.0;
        self.track(ui, name, value, range, &|v| if fine { format!("{v:.1}") } else { format!("{v:.0}") })
    }

    /// [`Look::slider`] in steps, so a width of exactly three is easy to hit.
    pub fn stepped(&self, ui: &mut egui::Ui, name: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>, step: f32) -> bool {
        let before = *value;
        let mut at = before;
        self.track(ui, name, &mut at, range, &|v| if step < 1.0 { format!("{v:.1}") } else { format!("{v:.0}") });
        if at != before {
            *value = (at / step).round() * step;
        }
        *value != before
    }

    /// [`Look::slider`] for a share of one, shown and set in whole percents.
    pub fn percent(&self, ui: &mut egui::Ui, name: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
        let before = *value;
        let mut at = before * 100.0;
        self.track(ui, name, &mut at, range.start() * 100.0..=range.end() * 100.0, &|v| format!("{v:.0}%"));
        if at != before * 100.0 {
            *value = at.round() / 100.0;
        }
        *value != before
    }

    fn track(&self, ui: &mut egui::Ui, name: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>, said: &dyn Fn(f32) -> String) -> bool {
        let (min, max) = (*range.start(), *range.end());
        let before = *value;
        self.named(ui, name, egui::Sense::hover(), |ui| {
            // The track takes the rest, short of the value.
            let width = (ui.available_width() - 48.0).clamp(24.0, 200.0);
            // A finger's height on a phone (widgets/touch.rs), the knob's elsewhere; drawn on the centre line.
            let height = (self.knob * 2.0 + 4.0).max(widgets::touch::min(ui).y);
            let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::click_and_drag());
            let response = response.called(name);
            // A hint waiting from `with_hint` goes on the track; any other says what dragging it does.
            let response = match hint::pending(ui) {
                Some(key) => response.hint(key),
                None => response.hint("theme_page.controls.slider_hint"),
            };
            if response.dragged() || response.clicked() {
                if let Some(pos) = response.interact_pointer_pos() {
                    *value = min + ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) * (max - min);
                }
            }
            if ui.is_rect_visible(rect) {
                let share = if (max - min).abs() < f32::EPSILON { 0.5 } else { ((*value - min) / (max - min)).clamp(0.0, 1.0) };
                let (middle, at, half) = (rect.center().y, rect.left() + share * rect.width(), self.track_height / 2.0);
                let round = CornerRadius::same(half as u8);
                let bar = |to: f32| egui::Rect::from_min_max(egui::pos2(rect.left(), middle - half), egui::pos2(to, middle + half));
                ui.painter().rect_filled(bar(rect.right()), round, self.track);
                ui.painter().rect_filled(bar(at), round, self.accent);
                let knob = if response.hovered() || response.dragged() { self.accent_hover } else { self.accent };
                ui.painter().circle_filled(egui::pos2(at, middle), self.knob, knob);
            }
            ui.add_space(self.knob); // clear of the knob at the far end
            ui.label(RichText::new(said(*value)).size(self.small).color(self.notes));
        });
        (*value - before).abs() > f32::EPSILON
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A SQUARE IS THE COLOUR IT STANDS FOR (BUG-720), drawing it changes nothing, and a black one has a
    /// line round it to be found by.
    #[test]
    fn a_square_is_the_colour_it_stands_for() {
        let ctx = crate::gui::headless::context();
        let theme = Theme::as_shipped();
        theme.apply_to_egui(&ctx);
        let look = Look::of(theme);
        let mut colors = [theme.accent, theme.info, (0.0, 0.0, 0.0, 1.0)];
        let kept = colors;
        let out = ctx.run_pass(egui::RawInput::default(), |ctx| {
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    for (at, color) in colors.iter_mut().enumerate() {
                        assert!(!look.color(ui, &at.to_string(), color), "drawing one is no change");
                    }
                })
            });
        });
        assert_eq!(colors, kept);
        let boxes: Vec<_> = out.shapes.iter().filter_map(|s| if let egui::Shape::Rect(r) = &s.shape { Some(r) } else { None }).collect();
        for color in kept {
            assert!(boxes.iter().any(|r| r.fill == Theme::c32(&color)), "{color:?} is drawn as itself");
        }
        assert!(boxes.iter().filter(|r| r.stroke.color == look.track).count() >= 3, "each has a line round it");
    }
}
