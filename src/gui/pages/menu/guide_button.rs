//! THE GUIDE BUTTON (docs/design/page-guides.md, 2026-12-24): folds this page's guide and opens it again
//! (widgets/page_guide.rs). The operator: "Does everything have their guide/tutorial built into them? I
//! imagine most should be always visible since we have so much screen real estate."
//!
//! - **With the four corners** it stands on a band of its own between the language button and the bell, its
//!   yellow halfway between theirs (theme/realm_shades.rs `warning_between`); the bell stays the last, so the
//!   pop-up notices still come out from under it.
//! - **With the two rows** it stands left of the language button, with the one row left of the chat button.
//! - **Never over the page**: a folded guide leaves nothing on the page, so this is the way back to it. A page
//!   with no guide has no use for it, and it is drawn off.
//! - A phone has the ? button and the Menu's Help, which show the same words.
//!
//! COST: one icon and one click area, on frames the app draws anyway.

use egui::{Id, Pos2, Rect, Sense};
use humanity_core::i18n::t;

use super::{corners, realm_buttons as rb};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;
use crate::gui::widgets::{icons, page_guide};
use crate::gui::GuiState;

use super::language_button::At;

/// The button, by egui id.
pub(crate) const BUTTON_ID: &str = "nav_guide";

/// Draw the button in `rect`; a press folds the page's guide, or opens it.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, rect: Rect, at: At) {
    let ctx = ui.ctx().clone();
    let page = state.shell.active_page;
    let (has, shows) = (page_guide::has(&ctx, page), page_guide::shows(&ctx, page));
    let words = t("page_guide.button");
    let resp = em::named(ui.interact(rect, Id::unique(BUTTON_ID), Sense::click()), has, Some(shows), words);
    let hint = if has { "page_guide.button_hint" } else { "page_guide.button_none" };
    let resp = match at {
        At::Bar(foot) => resp.called(words).hint_below(foot, hint),
        At::Band(_) => {
            let (spot, pivot) = corners::hint_spot(&ctx, theme, rect);
            resp.called(words).hint_at(spot, pivot, hint)
        }
    };
    match at {
        At::Bar(_) => rb::face(ui.painter(), theme, rect, &resp, icons::named("lifebuoy"), None, shows, rb::Ground::Page(theme.accent()), false),
        At::Band(band) => {
            let fill = theme.warning_between();
            let ink = Theme::ink_on(fill).gamma_multiply(if has { 1.0 } else { theme.off_solid });
            corners::paint_icon_band(ui.painter(), theme, &band, fill, ink, "lifebuoy", has && (resp.hovered() || resp.has_focus()), resp.has_focus());
        }
    }
    if resp.clicked() {
        page_guide::press(&ctx, state, page);
    }
}

/// The band's own middle, for the bar (bar.rs).
pub(crate) fn on_band(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, band: [Pos2; 4]) {
    draw(ui, theme, state, corners::band_rect(&band), At::Band(band));
}

#[cfg(test)]
#[path = "guide_button_tests.rs"]
mod tests;
