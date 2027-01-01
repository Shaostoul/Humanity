//! Save, and the way back, side by side (2026-12-25, Server settings). While something typed is not saved: Save,
//! and "Put back as it was", which drops it. Once all is saved: a check mark that says so and, after a Save, the
//! same way back, which now undoes that Save. Every form has it, so one press always leads back.

use egui::{RichText, Ui, Vec2};
use humanity_core::i18n::t;

use super::{icons, Button};
use crate::gui::theme::Theme;

/// What was pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressed {
    Save,
    PutBack,
}

/// What Save does here, and what the way back undoes after a Save: the keys of the two hints.
#[derive(Debug, Clone, Copy)]
pub struct Hints {
    pub save: &'static str,
    pub undo: &'static str,
}

/// Draw them in the caller's row. `changed`: something typed is not saved. `undo`: a Save can be undone.
pub fn show(ui: &mut Ui, theme: &Theme, changed: bool, undo: bool, hints: Hints) -> Option<Pressed> {
    let mut pressed = None;
    if changed {
        if Button::primary(t("common.save")).hint_dyn(hints.save).show(ui, theme) {
            pressed = Some(Pressed::Save);
        }
    } else {
        let (at, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_body), egui::Sense::hover());
        icons::paint_check(ui.painter(), at, theme.success());
        ui.label(RichText::new(t("save_row.all_saved")).size(theme.font_size_body).color(theme.success()));
    }
    let hint = if changed { "save_row.put_back_typed_hint" } else { hints.undo };
    if (changed || undo) && Button::secondary(t("save_row.put_back")).hint_dyn(hint).show(ui, theme) {
        pressed = Some(Pressed::PutBack);
    }
    pressed
}
