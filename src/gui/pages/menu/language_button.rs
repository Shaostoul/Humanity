//! THE LANGUAGE BUTTON (docs/design/navigation-redesign.md 13.24, 2026-12-22). The operator, looking
//! at the website's top right corner: "How is someone supposed to change the language on the web
//! presently? We should add it to the settings bar to the right of the WIP bar and left of the lock."
//!
//! - **With the four corners** it stands on a band of its own left of the WIP badge, a darker yellow than
//!   the badge's (13.28, 2026-12-23, the operator: "We need to add the language selector to the left of the
//!   WIP button with a darker yellow background."; corners.rs `TopRightBands`), its list opening under the
//!   bar. Until then it was the first button in System's column.
//! - **With the other bars** it stands beside "How buttons show" in the two rows (escape_menu.rs),
//!   and at the end of the Menu page's header, left of the chat button (mod.rs `header`), a phone's
//!   place for it: the bar there has no room, and the three lines that open the Menu need no words
//!   to be known.
//! - **Someone stuck in a language they cannot read can use it**: the picture is the usual one for
//!   translation (a Chinese character and an A, drawn by this project), and its list holds nothing
//!   but every language's own name in its own script (`humanity_core::i18n::languages`, one per file
//!   in `data/i18n/`), the one in use marked.
//! - **A choice takes at once and stays on the page you are on**: what Settings > App > Language does
//!   (title_language.rs `apply`), so the two always show the same one.
//! - **By keyboard**: a Tab stop between the bell and the WIP badge; Enter opens the list, Tab or the arrows
//!   go along it, Enter chooses, Escape closes it; the button takes the keyboard back either way.
//!
//! COST: one icon and one click area; the list is egui's own drop-down while it is open.

use egui::{FontId, Id, Pos2, Rect, Sense, Vec2};
use humanity_core::i18n::{self, t};

use super::{corners, realm_buttons as rb};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::{self, Hint};
use crate::gui::widgets::{drop_down, icons};
use crate::gui::GuiState;

/// The button, by egui id.
pub(crate) const BUTTON_ID: &str = "nav_language";
/// Its list, by egui id.
pub(crate) const LIST_ID: &str = "nav_language_list";
/// The list's least width.
const LIST_WIDTH: f32 = 160.0;

/// Where the button stands, which says how it looks. Its hint and its list open under the bar's foot,
/// over nothing in the bar.
#[derive(Clone, Copy)]
pub(crate) enum At {
    /// In a bar whose foot is at this line.
    Bar(f32),
    /// On its band beside the WIP badge, with the four corners.
    Band([Pos2; 4]),
}

/// Its width in a bar: an icon's button.
pub fn width(theme: &Theme) -> f32 {
    rb::icon_width(theme)
}

/// A language's row in the list, by egui id.
pub(crate) fn row_id(code: &str) -> Id {
    Id::unique((LIST_ID, code))
}

/// Draw the button in `rect` and its list while it is open.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, rect: Rect, at: At) {
    let ctx = ui.ctx().clone();
    let list = Id::unique(LIST_ID);
    let was_open = egui::Popup::is_id_open(&ctx, list);
    let words = t("nav.language");
    let resp = em::named(ui.interact(rect, Id::unique(BUTTON_ID), Sense::click()), true, Some(was_open), words);
    // While its list is open under it, its own words would stand over it.
    let resp = match at {
        _ if was_open => resp,
        At::Bar(foot) => resp.called(words).hint_below(foot, "nav.language_hint"),
        At::Band(_) => {
            let (spot, pivot) = corners::hint_spot(&ctx, theme, rect);
            let [ground, _] = theme.warning_steps();
            resp.called(words).pictured("translate").hint_at(spot, pivot, theme.tint(ground, theme.warning()), "nav.language_hint")
        }
    };
    let foot = match at {
        At::Bar(foot) => {
            rb::face(ui.painter(), theme, rect, &resp, icons::named("translate"), None, was_open, rb::Ground::Page(theme.accent()), false);
            foot
        }
        At::Band(band) => {
            let [fill, _] = theme.warning_steps();
            corners::paint_icon_band(ui.painter(), theme, &band, fill, Theme::ink_on(fill), "translate", resp.hovered() || resp.has_focus() || was_open, resp.has_focus());
            rect.bottom()
        }
    };
    let close = egui::PopupCloseBehavior::CloseOnClick;
    let chosen = state.prefs.settings.language.clone();
    // Under the bar, not under the button's own row: a list must not cover the rows beside it.
    let picked = drop_down::drop_down(&hint::below(&resp, foot.max(rect.bottom())), list, false, close, |ui| rows(ui, theme, &chosen)).flatten();
    if let Some(code) = picked {
        if crate::gui::pages::title::language::apply(&ctx, &mut state.prefs.settings.language, &code) {
            state.prefs.settings_dirty = true;
        }
        egui::Popup::close_id(&ctx, list);
    }
    // Closed from the keyboard: the button takes it back.
    let closed = was_open && !egui::Popup::is_id_open(&ctx, list);
    if closed && !ctx.input(|i| i.pointer.any_click()) {
        resp.request_focus();
    }
}

/// Every language by its own name, `chosen` marked. The one pressed, if another.
fn rows(ui: &mut egui::Ui, theme: &Theme, chosen: &str) -> Option<String> {
    let mut picked = None;
    ui.set_min_width(LIST_WIDTH);
    let tall = em::primary_button_height(ui.ctx(), theme);
    let font = FontId::proportional(theme.font_size_body);
    for (code, name) in i18n::languages() {
        let on = code == chosen;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), tall), Sense::hover());
        let resp = ui.interact(rect, row_id(code), Sense::click()); // hint-exempt: a language's own name says it, and a hint would lie over the list
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, name));
        rb::face(ui.painter(), theme, rect, &resp, None, Some((name, &font)), on, rb::Ground::Page(theme.accent()), false);
        if resp.clicked() {
            picked = (!on).then(|| code.to_string());
        }
    }
    picked
}

#[cfg(test)]
#[path = "language_button_tests.rs"]
mod tests;
