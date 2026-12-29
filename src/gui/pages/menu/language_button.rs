//! THE LANGUAGE BUTTON (docs/design/navigation-redesign.md 13.24, 2026-12-22). The operator, looking
//! at the website's top right corner: "How is someone supposed to change the language on the web
//! presently? We should add it to the settings bar to the right of the WIP bar and left of the lock."
//!
//! - **It shows the language in use by its own short name** (13.32, 2026-12-25, the operator: "Let's go
//!   with the code like en"): `meta.short` of the language's own file in `data/i18n/`, "EN", "ES", "中文".
//!   Until then it showed the picture for translation, which stands at the top of its list now.
//! - **With the four corners** it stands on a band of its own left of the size of everything, a darker
//!   yellow than the badge's (13.28, 2026-12-23, the operator: "We need to add the language selector to the
//!   left of the WIP button with a darker yellow background."; corners.rs `TopRightBands`), its list opening
//!   under the bar. Until then it was the first button in System's column.
//! - **With the other bars** it stands beside the size and "How buttons show" in the two rows
//!   (escape_menu.rs), and at the end of the Menu page's header, left of the size and the chat button
//!   (mod.rs `header`), a phone's place for it: the bar there has no room, and the three lines that open
//!   the Menu need no words to be known.
//! - **Someone stuck in a language they cannot read can use it**: its list opens with the usual picture
//!   for translation (a Chinese character and an A, drawn by this project) and holds nothing else but every
//!   language's own name in its own script (`humanity_core::i18n::languages`, one per file in
//!   `data/i18n/`), the one in use marked.
//! - **A choice takes at once and stays on the page you are on**: what Settings > App > Language does
//!   (title_language.rs `apply`), so the two always show the same one.
//! - **By keyboard**: a Tab stop between the bell and the size of everything; Enter opens the list, Tab or the arrows
//!   go along it, Enter chooses, Escape closes it; the button takes the keyboard back either way.
//!
//! COST: word_button.rs's; the list is egui's own drop-down while it is open.

use egui::{FontId, Id, Rect, Sense, Vec2};
use humanity_core::i18n::{self, labelled, t};

use super::{realm_buttons as rb, word_button};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::{drop_down, hint, icons};
use crate::gui::GuiState;

pub(crate) use word_button::At;

/// The button, by egui id.
pub(crate) const BUTTON_ID: &str = "nav_language";
/// Its list, by egui id.
pub(crate) const LIST_ID: &str = "nav_language_list";
/// The list's least width.
const LIST_WIDTH: f32 = 160.0;

/// Its width in a bar.
pub fn width(ctx: &egui::Context, theme: &Theme) -> f32 {
    word_button::width(ctx, theme, &[i18n::short()])
}

/// What it is called: "Language: English", the language by its own name.
pub(crate) fn name() -> String {
    let own = i18n::languages().into_iter().find(|(code, _)| *code == i18n::language()).map_or("", |(_, name)| name);
    labelled(t("nav.language"), own)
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
    let resp = word_button::draw(ui, theme, BUTTON_ID, rect, at, i18n::short(), &name(), "nav.language_hint", was_open, Some("translate"));
    let close = egui::PopupCloseBehavior::CloseOnClick;
    let chosen = state.prefs.settings.language.clone();
    // Under the bar, not under the button's own row: a list must not cover the rows beside it.
    let picked = drop_down::drop_down(&hint::below(&resp, at.foot(rect)), list, false, close, |ui| rows(ui, theme, &chosen)).flatten();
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

/// The picture for translation, then every language by its own name, `chosen` marked. The one pressed, if
/// another.
fn rows(ui: &mut egui::Ui, theme: &Theme, chosen: &str) -> Option<String> {
    let mut picked = None;
    ui.set_min_width(LIST_WIDTH);
    let tall = em::primary_button_height(ui.ctx(), theme);
    let font = FontId::proportional(theme.font_size_body);
    let (top, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), tall), Sense::hover());
    if let Some(icon) = icons::named("translate") {
        icon.paint(ui.painter(), Rect::from_center_size(top.center(), Vec2::splat(theme.nav_icon_size * 1.4)), theme.text_secondary());
    }
    for (code, name) in i18n::languages() {
        let on = code == chosen;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), tall), Sense::hover());
        let resp = ui.interact(rect, row_id(code), Sense::click()); // hint-exempt: a language's own name says it, and a hint would lie over the list
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, name));
        rb::face(ui.painter(), theme, rect, &resp, None, Some((name, &font)), None, on, rb::Ground::Page(theme.accent()), false);
        if resp.clicked() {
            picked = (!on).then(|| code.to_string());
        }
    }
    picked
}

#[cfg(test)]
#[path = "language_button_tests.rs"]
mod tests;
