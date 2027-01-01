//! A HOME THAT IS SHUT TO YOU, IN BIG WORDS over the middle of the screen, for as long as you walk against it. The server stands whoever
//! steps into somebody's home back outside (relay/handlers/move_check.rs), and until 2026-12-31 a small line in the corner said so: the
//! operator, a guest on their own server, was put back 57 times and never saw it.

use std::time::{Duration, Instant};

use egui::{Align2, Painter, Rect, Vec2};
use humanity_core::i18n::t;

use super::pages::hud::text_shadowed;
use super::theme::Theme;
use super::{GuiPage, GuiState};

/// How long the words stay after the last time you were stood outside: about as long as it takes to read them.
const STAYS: Duration = Duration::from_secs(4);
/// How far over the middle of the screen they stand, as a part of its height: clear of the crosshair and of what it says.
const OVER_THE_MIDDLE: f32 = 0.2;

/// Why you stand outside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shut {
    NotLetIn,
    VisitOver,
    ShownOut,
}

impl Shut {
    /// By the reason the server gives with the correction; None for every other one.
    pub fn of(reason: &str) -> Option<Shut> {
        match reason {
            "not_let_in" => Some(Shut::NotLetIn),
            "visit_over" => Some(Shut::VisitOver),
            "shown_out" => Some(Shut::ShownOut),
            _ => None,
        }
    }

    /// The big words, and the line under them: what you can do.
    pub fn words(self) -> [&'static str; 2] {
        match self {
            Shut::NotLetIn => [t("home_shut.not_let_in"), t("home_shut.not_let_in_line")],
            Shut::VisitOver => [t("home_shut.visit_over"), t("home_shut.visit_over_line")],
            Shut::ShownOut => [t("home_shut.shown_out"), t("home_shut.shown_out_line")],
        }
    }
}

/// The server stood the player outside a home for `reason`. True when the big words say it; false for another reason, and with a page
/// open, over which they are not drawn: then the notice says it.
pub fn stood_outside(state: &mut GuiState, reason: &str, now: Instant) -> bool {
    let shut = Shut::of(reason).filter(|_| state.shell.active_page == GuiPage::None);
    if let Some(shut) = shut {
        state.homes.shut = Some((shut, now));
    }
    shut.is_some()
}

/// The words, while they stay (the HUD's painter).
pub fn paint(painter: &Painter, theme: &Theme, screen: Rect, state: &GuiState, now: Instant) {
    let Some((shut, _)) = state.homes.shut.filter(|(_, at)| now.duration_since(*at) < STAYS) else { return };
    let at = screen.center() - Vec2::Y * screen.height() * OVER_THE_MIDDLE;
    let [big, line] = shut.words();
    text_shadowed(painter, at, Align2::CENTER_BOTTOM, big, theme.font_size_title, theme.text_primary());
    text_shadowed(painter, at + Vec2::Y * theme.spacing_xs, Align2::CENTER_TOP, line, theme.font_size_heading, theme.text_primary());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE THREE REASONS ARE SAID IN BIG WORDS, and nothing else is; with a page open they are left to the notice, for nobody would see them.
    #[test]
    fn whoever_is_stood_outside_a_home_reads_why_in_big_words() {
        let (theme, now) = (crate::gui::theme::load_theme(), Instant::now());
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let screen = Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1707.0, 960.0));
        let drawn = |state: &GuiState, now: Instant, words: &str| {
            let out = ctx.run_pass(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ctx| {
                paint(&ctx.layer_painter(egui::LayerId::background()), &theme, screen, state, now);
            });
            crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).map(|f| f.rect)
        };
        for reason in ["not_let_in", "visit_over", "shown_out"] {
            let mut state = GuiState::default();
            state.shell.active_page = GuiPage::None;
            assert!(stood_outside(&mut state, reason, now), "{reason}");
            for words in Shut::of(reason).unwrap().words() {
                let at = drawn(&state, now, words).unwrap_or_else(|| panic!("{reason}: {words:?} is drawn"));
                assert!(at.height() >= theme.font_size_heading && at.bottom() < screen.center().y - 60.0 && screen.contains_rect(at), "{reason}: {words:?} at {at:?}");
            }
            assert!(drawn(&state, now + STAYS, Shut::of(reason).unwrap().words()[0]).is_none(), "{reason}: gone after a while");
            let mut state = GuiState::default();
            state.shell.active_page = GuiPage::Avatar;
            assert!(!stood_outside(&mut state, reason, now) && state.homes.shut.is_none(), "{reason}: on a page the notice says it");
        }
        let mut state = GuiState::default();
        state.shell.active_page = GuiPage::None;
        assert!(!stood_outside(&mut state, "too_fast", now) && state.homes.shut.is_none(), "walking too fast has its own notice");
    }

    /// The reasons are the server's own words.
    #[cfg(feature = "relay")]
    #[test]
    fn the_servers_reasons_are_known() {
        use crate::relay::handlers::move_check::{NOT_LET_IN, SHOWN_OUT, VISIT_OVER};
        assert_eq!([NOT_LET_IN, VISIT_OVER, SHOWN_OUT].map(Shut::of), [Some(Shut::NotLetIn), Some(Shut::VisitOver), Some(Shut::ShownOut)]);
    }
}
