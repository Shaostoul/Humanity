//! THE BELL (docs/design/navigation-redesign.md 13.28, 2026-12-23): with the four corners, a band at the
//! far end of what stands beside System's corner, left of the language. The operator, 2026-12-23:
//! "Then to the left of that the notifcation bell with an even dark yellow background while there's a new
//! notification. Black background while no new notification."
//!
//! - **Two numbers since 13.32** (2026-12-25, the operator: "Let's do the bell and language one too"; "Then
//!   for the notification bell we can now have two numbers. One above and below which could symbolize
//!   different types of notifications? Real vs game?"): the band is as narrow as WIP's, the bell turned
//!   with it, and along the slant above it stands how many wait from people and real life, in Life's pink,
//!   below it how many from the game, in Play's green. None is not drawn; past nine it is "9+". Which kind
//!   counts where is that kind's `group` in data/notifications/notifications.json. Their places tell them
//!   apart, not their colours alone, and the name says both in words.
//! - **Yellow while a notice waits**: the lowest of the yellows (theme/realm_shades.rs `warning_steps`)
//!   under a line of the one above it; with none waiting, the bar's own black under the same line.
//! - **A press opens the chat at the Notices** (gui/chat_box.rs `press_bell`), the place in the chat's list
//!   they have had since 2026-12-18 ("I think the bell should just open chat. Notifications can be a
//!   channel in the chat"), and a press again closes it. Shown, they are seen, and the bell goes black.
//! - **The pop-up notices come out from under it** (widgets/toasts.rs): it is the last of the bands.
//! - The chat button on Society's end keeps the dot for a conversation not read; the count of notices is
//!   here alone, so it is not said twice. In the two rows and on a phone there is no bell: the chat button
//!   there carries the count, as before.
//!
//! WHAT IS DATA: its words (`notifications.channel` its name, `notifications.bell_hint`), the two groups and
//! their colours (notifications.json `groups`), its yellows (the theme's `warning`, steps down).
//!
//! COST: one band, one icon, two short numbers and one click area, on frames the app draws anyway; it reads
//! the counts the list keeps, never the list.

use egui::{Color32, FontId, Id, Pos2, Rect, Sense, Shape, Stroke, Vec2};

use super::corners;
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::{chat_button, hint::Hint, icons};
use crate::gui::GuiState;

/// The bell's click area, by egui id.
pub(crate) const BELL_ID: &str = "nav_bell";
/// The numbers' font, as a share of the bar's words'.
const NUMBER: f32 = 0.85;
/// How much of its font's size a digit is tall.
const DIGIT: f32 = 0.72;

/// What the bell shows for `n` notices of one group: nothing for none, the number up to nine, then "9+".
pub(crate) fn number(n: usize) -> Option<String> {
    match n {
        0 => None,
        1..=9 => Some(n.to_string()),
        _ => Some("9+".to_string()),
    }
}

/// Draw the bell on `band` in the top bar's `ui`; a press opens the chat at the Notices, or closes it.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, band: &[Pos2; 4]) {
    let ctx = ui.ctx().clone();
    let unseen = state.updates.notify.list.unseen_by_group();
    let open = crate::gui::chat_box::notices_show(&ctx, state);
    let rect = corners::band_rect(band);
    let name = chat_button::notices_by_group(humanity_core::i18n::t("notifications.channel"), unseen);
    let (at, pivot) = corners::hint_spot(&ctx, theme, rect);
    let resp = em::named(ui.interact(rect, Id::unique(BELL_ID), Sense::click()), true, Some(open), &name).called(&name).pictured("bell").hint_at(at, pivot, "notifications.bell_hint");
    let yellow = theme.warning_steps();
    let new = unseen.iter().any(|n| *n > 0);
    let (fill, ink) = if new { (yellow.low, Theme::ink_on(yellow.low)) } else { (theme.bg_primary(), theme.text_primary()) };
    let p = ui.painter();
    let strong = resp.hovered() || resp.has_focus() || open;
    p.add(corners::band_shape(theme, band, fill, strong));
    // The line that keeps the band's shape on the bar's black, all of it inside the band.
    let line = theme.nav_active_border_width;
    if !strong {
        p.add(Shape::Path(egui::epaint::PathShape {
            points: band.to_vec(),
            closed: true,
            fill: Color32::TRANSPARENT,
            stroke: egui::epaint::PathStroke::from(Stroke::new(line, yellow.deep)).inside(),
        }));
    }
    if resp.has_focus() {
        p.add(Shape::closed_line(band.to_vec(), theme.focus_stroke_on(fill)));
    }
    let angle = corners::slant(band);
    let side = theme.nav_icon_size.min(rect.height());
    if let Some(icon) = icons::named("bell") {
        icon.paint_turned(p, Rect::from_center_size(rect.center(), Vec2::splat(side)), ink, angle);
    }
    // Each number in the middle of what the slant leaves between the bell and the band's end.
    let size = theme.font_size_body * NUMBER;
    let along = Vec2::angled(angle);
    let from = side * 0.5 + 1.0;
    let to = (rect.height() * 0.5 - line) * std::f32::consts::SQRT_2 - size * DIGIT * 0.5;
    for ((group, n), toward) in crate::notifications::data::get().groups.iter().zip(unseen).zip([-1.0_f32, 1.0]) {
        let Some(written) = number(n) else { continue };
        let colour = crate::gui::navigation::realm_shades_of(&group.colour).map_or(ink, |shades| theme.number_on(shades(theme).middle, fill));
        let lay = |size: f32| p.layout_no_wrap(written.clone(), FontId::proportional(size), colour);
        let g = lay(size);
        let room = to - from;
        let g = if g.size().x > room { lay(size * room / g.size().x) } else { g };
        p.add(corners::turned(g, rect.center() + along * (toward * (from + to) * 0.5), angle, colour));
    }
    if resp.clicked() {
        crate::gui::chat_box::press_bell(&ctx, state);
    }
}

#[cfg(test)]
#[path = "bell_tests.rs"]
mod tests;
