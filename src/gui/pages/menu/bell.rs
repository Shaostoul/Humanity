//! THE BELL (docs/design/navigation-redesign.md 13.28, 2026-12-23): with the four corners, a band at the
//! far end of what stands beside System's corner, left of the language button. The operator, 2026-12-23:
//! "Then to the left of that the notifcation bell with an even dark yellow background while there's a new
//! notification. Black background while no new notification."
//!
//! - **Yellow while a notice waits**: the deepest of the three yellows (theme/realm_shades.rs
//!   `warning_steps`) with how many in the unread pill, so it is not said by colour alone; with none
//!   waiting, the bar's own black with a line of that yellow round it.
//! - **A press opens the chat at the Notices** (gui/chat_box.rs `press_bell`), the place in the chat's list
//!   they have had since 2026-12-18 ("I think the bell should just open chat. Notifications can be a
//!   channel in the chat"), and a press again closes it. Shown, they are seen, and the bell goes black.
//! - **The pop-up notices come out from under it** (widgets/toasts.rs): it is the last band of the three.
//! - The chat button on Society's end keeps the dot for a conversation not read; the count of notices is
//!   here alone, so it is not said twice. In the two rows and on a phone there is no bell: the chat button
//!   there carries the count, as before.
//!
//! WHAT IS DATA: its words (`notifications.channel` its name, `notifications.bell_hint`), its yellow (the
//! theme's `warning`, two steps down).
//!
//! COST: one band, one icon, one short number and one click area, on frames the app draws anyway; it reads
//! the count the list keeps, never the list.

use egui::{Id, Pos2, Sense, Shape, Stroke};

use super::corners;
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::{chat_button, hint::Hint};
use crate::gui::GuiState;

/// The bell's click area, by egui id.
pub(crate) const BELL_ID: &str = "nav_bell";

/// Draw the bell on `band` in the top bar's `ui`; a press opens the chat at the Notices, or closes it.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, band: &[Pos2; 4]) {
    let ctx = ui.ctx().clone();
    let unseen = state.updates.notify.list.unseen();
    let open = crate::gui::chat_box::notices_show(&ctx, state);
    let rect = corners::band_rect(band);
    let name = chat_button::notices_label(unseen);
    let (at, pivot) = corners::hint_spot(&ctx, theme, rect);
    let resp = em::named(ui.interact(rect, Id::unique(BELL_ID), Sense::click()), true, Some(open), &name);
    let [_, yellow] = theme.warning_steps();
    let strong = resp.hovered() || resp.has_focus() || open;
    let (fill, ink) = if unseen > 0 { (yellow, Theme::ink_on(yellow)) } else { (theme.bg_primary(), theme.text_primary()) };
    let resp = resp.called(&name).pictured("bell").hint_at(at, pivot, theme.tint(fill, yellow), "notifications.bell_hint");
    let square = corners::paint_icon_band(ui.painter(), theme, band, fill, ink, "bell", strong, resp.has_focus());
    if unseen == 0 && !strong {
        ui.painter().add(Shape::closed_line(band.to_vec(), Stroke::new(crate::gui::theme::LINE, yellow)));
    }
    if let Some(count) = chat_button::count_text(unseen) {
        chat_button::paint_count(ui.painter(), theme, square, &count);
    }
    if resp.clicked() {
        crate::gui::chat_box::press_bell(&ctx, state);
    }
}

#[cfg(test)]
#[path = "bell_tests.rs"]
mod tests;
