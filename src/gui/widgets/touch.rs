//! A finger's controls on a phone (2026-11-27; docs/design/phone-tester-path.md).
//!
//! WHY. A tester on a phone works the app with a finger: every control has to be at least the
//! theme's `touch_target` (44 points by default, Theme > Buttons and sizes) tall and wide. Apple's minimum
//! is "44x44 pt for all controls" (Human Interface Guidelines, Accessibility, read 2026-11-27) and
//! WCAG 2.2's 2.5.5 Target Size (Enhanced) asks 44 by 44 CSS pixels. egui raises an ordinary
//! button, a combo box and a selectable row to the style's `interact_size` (which the phone's touch
//! sizes set, `Theme::touch_style`), but not a SMALL button (egui leaves it at its text's height,
//! about 16 points), a text box (its text's height and a 2-point margin, about 24) or a button with
//! one short word (as wide as its word): measured at 412 points by gui/phone_path_tests.rs.
//!
//! WHAT. [`target`] says whether the phone's touch sizes are on, and how big; the controls egui does
//! not raise are drawn through this module, which raises them while they are on and draws them
//! exactly as before on a desktop:
//! - [`small_button`] in place of egui's `ui.small_button` (refused elsewhere by
//!   `tests/touch_widgets_lint.rs`);
//! - [`TouchField::touch`] on a text box built with `egui::TextEdit` (every box on the tester's path
//!   has it, held there by gui/phone_path_tests.rs; the shared secret field and search bar carry it);
//! - the universal [`super::Button`] takes [`min`] as its least size.

use egui::{Context, Id, Response, Ui, Vec2, WidgetText};

fn flag() -> Id {
    Id::unique("touch_target_on")
}

/// Turn the touch sizes on for `ctx` (the phone, or a phone test) at `target` points, or off.
/// `Theme::touch_style` calls it.
pub fn set(ctx: &Context, target: Option<f32>) {
    ctx.data_mut(|d| match target {
        Some(t) => _ = d.insert_temp(flag(), t),
        None => d.remove::<f32>(flag()),
    });
}

/// The touch target in points while the phone's touch sizes are on; `None` on a desktop.
pub fn target(ctx: &Context) -> Option<f32> {
    ctx.data(|d| d.get_temp::<f32>(flag()))
}

/// The least size a control gets: a touch target square on a phone, nothing on a desktop.
pub fn min(ui: &Ui) -> Vec2 {
    target(ui.ctx()).map_or(Vec2::ZERO, |t| Vec2::splat(t))
}

/// egui's small button, a finger's size on a phone: there a normal button at least [`min`] (the
/// small text kept), on a desktop exactly `ui.small_button`.
pub fn small_button(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    if target(ui.ctx()).is_some() {
        let least = min(ui);
        ui.add(egui::Button::new(text).min_size(least)) // hint-exempt: the caller gives the hint by key on the returned Response
    } else {
        ui.add(egui::Button::new(text).small()) // hint-exempt: the caller gives the hint by key on the returned Response
    }
}

/// Words that act as a link (a clickable label, as the bottom strip's What this means and Mute): on a
/// desktop exactly `Label::new(text).sense(Sense::click())`; on a phone the same words as a button
/// with no frame, at least [`min`], so the finger has a target around the words.
pub fn link(ui: &mut Ui, text: impl Into<WidgetText>) -> Response {
    if target(ui.ctx()).is_some() {
        let least = min(ui);
        ui.add(egui::Button::new(text).frame(false).min_size(least)) // hint-exempt: the caller gives the hint by key on the returned Response
    } else {
        ui.add(egui::Label::new(text).sense(egui::Sense::click())) // hint-exempt: the caller gives the hint by key on the returned Response
    }
}

/// A text box a finger can tap: at least a touch target tall on a phone, unchanged on a desktop.
pub trait TouchField {
    fn touch(self, ui: &Ui) -> Self;
}

impl TouchField for egui::TextEdit<'_> {
    fn touch(self, ui: &Ui) -> Self {
        match target(ui.ctx()) {
            // The line sits in the middle of the taller box, as it did while egui 0.34 and 0.35
            // dropped the height of a text box's `min_size` and the box was padded to the target
            // instead (egui 0.36 honours it again; a text box's text otherwise sits at its top left).
            Some(t) => self.min_size(Vec2::new(0.0, t)).align(egui::Align2::LEFT_CENTER),
            None => self,
        }
    }
}
