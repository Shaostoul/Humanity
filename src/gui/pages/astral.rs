//! OUT OF YOUR BODY (2026-12-26, docs/design/astral-projection.md): the line that says which key takes you home, and the question
//! that key asks. The flight, the body and the answers are engine/astral.rs; this only shows what `GuiState.world.astral` says.

use egui::{Align2, Context, FontId, Id, RichText};
use humanity_core::i18n::{t, tf};
use humanity_core::input::bindings::GameAction as GA;

use crate::gui::layers::{self, Layer};
use crate::gui::theme::Theme;
use crate::gui::widgets::painted_card::{PaintedCard, Place, Words};
use crate::gui::widgets::window_fit::Fitted as _;
use crate::gui::widgets::Button;
use crate::gui::GuiState;

/// How to end it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Back in your body, at once.
    Now,
    /// Pulled back to it, gliding.
    Pulled,
    /// Your body to where you are.
    BringBody,
}

/// What pulled you back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Hurt,
    Air,
    Moved,
}

impl Why {
    /// The words that say it.
    pub fn words(self) -> &'static str {
        match self {
            Why::Hurt => "astral.pulled_hurt",
            Why::Air => "astral.pulled_air",
            Why::Moved => "astral.pulled_moved",
        }
    }
}

/// Out of the body, as the screen shows it.
#[derive(Debug, Clone, Default)]
pub struct AstralState {
    pub out: bool,
    /// The question is up: the ghost holds still and the pointer is free.
    pub asks: bool,
    pub answer: Option<Answer>,
    /// The cheats are on, so the body may be brought.
    pub may_bring: bool,
    /// How far off the body is, metres, and how fast you fly.
    pub off_m: f32,
    pub speed_mps: f32,
    /// How dark the picture is on the way home with "Reduce motion" on, 0 to 1.
    pub dim: f32,
}
/// A length in words: metres, and kilometres from one on.
fn far(m: f32) -> String {
    if m < 1000.0 {
        tf("astral.metres", &[("n", &format!("{m:.0}"))])
    } else {
        tf("astral.kilometres", &[("n", &format!("{:.1}", m / 1000.0))])
    }
}

/// The line at the bottom, the question, and the dimming.
pub fn draw(ctx: &Context, theme: &Theme, state: &mut GuiState) {
    if !state.world.astral.out {
        return;
    }
    let dim = state.world.astral.dim;
    if dim > 0.0 {
        layers::painter(ctx, Id::unique("astral_dim"), Layer::PageFloat).rect_filled(ctx.content_rect(), 0.0, egui::Color32::from_black_alpha((235.0 * dim) as u8));
        return;
    }
    let key = |a: GA| state.prefs.keybinds.key_words(a);
    if !state.world.astral.asks {
        let a = &state.world.astral;
        let speed = format!("{:.*}", usize::from(a.speed_mps < 10.0), a.speed_mps);
        let words = tf("astral.line", &[("key", &key(GA::LeaveBody)), ("far", &far(a.off_m)), ("speed", &speed)]);
        PaintedCard::new(egui::Frame::popup(&ctx.global_style()))
            .max_width(620.0)
            .text(Words::new(words, FontId::proportional(theme.font_size_small), theme.text_secondary()))
            .paint(ctx, Id::unique("astral_line"), Layer::Tooltip, Place::Anchor(Align2::CENTER_BOTTOM, egui::vec2(0.0, -24.0)));
        return;
    }
    let (off, may_bring) = (far(state.world.astral.off_m), state.world.astral.may_bring);
    let keep = key(GA::MenuBack);
    let mut answer = None;
    let mut stay = false;
    layers::window(ctx, Id::unique("astral_asks"), t("astral.title"), Layer::PageFloat)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .default_width(360.0)
        .show_fitted(ctx, |ui| {
            ui.label(RichText::new(tf("astral.asks", &[("far", &off)])).size(theme.font_size_body).color(theme.text_primary()));
            ui.add_space(theme.spacing_sm);
            if Button::primary(t("astral.pulled")).hint("astral.pulled_hint").show(ui, theme) {
                answer = Some(Answer::Pulled);
            }
            if Button::secondary(t("astral.now")).hint("astral.now_hint").show(ui, theme) {
                answer = Some(Answer::Now);
            }
            if may_bring && Button::secondary(t("astral.bring")).hint("astral.bring_hint").show(ui, theme) {
                answer = Some(Answer::BringBody);
            }
            if Button::secondary(&tf("astral.stay", &[("key", &keep)])).hint("astral.stay_hint").show(ui, theme) {
                stay = true;
            }
        });
    if answer.is_some() || stay {
        let a = &mut state.world.astral;
        (a.answer, a.asks) = (answer, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_is_said_in_metres_and_from_a_thousand_in_kilometres() {
        assert_eq!((far(12.4), far(999.0), far(1500.0)), ("12 m".to_string(), "999 m".to_string(), "1.5 km".to_string()));
    }
}
