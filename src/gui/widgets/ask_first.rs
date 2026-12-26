//! A press that asks first (2026-12-25, Server settings): the button; once it was pressed, one sentence of what is
//! lost, the same press again in words ("Yes, ban them"), and "Leave it as it is". For what can't be undone, and
//! for what somebody would be sorry to have pressed by mistake.

use egui::{RichText, Ui};
use humanity_core::i18n::t;

use super::Button;
use crate::gui::theme::Theme;

/// One such press.
#[derive(Debug, Clone, Copy)]
pub struct Ask<'a> {
    /// What tells it from every other: `<what>:<whom>`.
    pub id: &'a str,
    /// The button, and the key of its hint.
    pub button: &'a str,
    pub hint: &'static str,
    /// What is lost, in one sentence.
    pub lost: &'a str,
    /// The words of the yes.
    pub yes: &'a str,
}

/// Draw it. `asking` holds the id of the one that asks now. True when the yes was pressed.
pub fn show(ui: &mut Ui, theme: &Theme, asking: &mut Option<String>, ask: Ask) -> bool {
    if asking.as_deref() != Some(ask.id) {
        if Button::danger(ask.button).hint_dyn(ask.hint).show(ui, theme) {
            *asking = Some(ask.id.to_string());
        }
        return false;
    }
    ui.add(egui::Label::new(RichText::new(ask.lost).size(theme.font_size_body).color(theme.danger())).wrap());
    ui.add_space(theme.spacing_sm);
    let mut yes = false;
    ui.horizontal_wrapped(|ui| {
        yes = Button::danger(ask.yes).hint("ask_first.yes_hint").show(ui, theme);
        if yes || Button::secondary(t("ask_first.leave")).hint("ask_first.leave_hint").show(ui, theme) {
            *asking = None;
        }
    });
    yes
}
