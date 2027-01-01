//! THE DOOR INTO THE WORLD (docs/design/navigation-redesign.md 13.14, 2026-12-15): with the four
//! corners, a band along the slanted end of the bottom-left corner's section (Play's) with a door on
//! it; pressing it goes straight into the world. The operator, 2026-12-15: "for play I like the idea
//! of the door for immediate entry on the sliver. Then play can bring up the pages/widgets for
//! characters, worlds, and what not."
//!
//! - **One press, straight in**: as the character played last and where (pages/avatar.rs
//!   `enter_world`, the one way in that Play's own Enter the world button takes); with nothing played
//!   yet the character picker opens first, as it does there.
//! - **Play's corner keeps its own job**: it opens Play's pages (characters, your home, quests and the
//!   rest), so the band is the quick way in and the corner the way to everything else.
//! - Resting on it, or reaching it with Tab, says what it does.
//!
//! WHAT IS DATA: its words (`realm.door_label`, its screen-reader name, and `realm.door_hint`), its
//! colour (its corner's middle shade, 13.26, in Theme > Menu and corners under The four corners), the door in
//! whichever of the light or dark text colour stands out more on it (corners.rs `ink_on`).
//!
//! COST: one band, one small painted door and one click area, on frames the app draws anyway.

use egui::{Id, Pos2, Sense};
use humanity_core::i18n::t;

use super::corners;
use crate::gui::navigation::Corner;
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;
use crate::gui::GuiState;

/// The door's click area, by egui id.
const DOOR_ID: &str = "nav_door";

/// The door's band: wide enough for the door's square to stand inside its slant
/// (corners.rs `icon_band_width`, the chat button's too), along the outside of the bottom-left corner's
/// `section`.
pub fn band(ctx: &egui::Context, theme: &Theme, section: &[Pos2; 4]) -> [Pos2; 4] {
    // As wide as the longer of its two words, so that the bar beside it never moves.
    let words = [t("realm.door_continue"), t("realm.door_start")].map(|w| corners::word_room(ctx, theme, w));
    corners::sliver(section, Corner::BottomLeft, corners::icon_band_width(ctx, theme) + words[0].max(words[1]))
}

/// Draw the door on `band` in the bottom bar's `ui`; a press goes into the world.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, band: &[Pos2; 4]) {
    let rect = corners::band_rect(band);
    let (at, pivot) = corners::hint_spot(ui.ctx(), theme, rect);
    let name = t("realm.door_label");
    let resp = em::named(ui.interact(rect, Id::unique(DOOR_ID), Sense::click()), true, None, name).called(name).pictured("door").hint_at(at, pivot, "realm.door_hint");
    // Its corner's middle shade, edged in it too (white under the pointer).
    let fill = corners::band_colour(theme, Corner::BottomLeft);
    // It says what it does (operator, 2026-12-29: "Maybe the door is the problem without the text", "With game being the bottom with...
    // continue?"): Continue goes back to the world they were in last, and somebody who has not played yet has nothing to continue.
    let words = if state.player.launcher_last_world.is_empty() { t("realm.door_start") } else { t("realm.door_continue") };
    corners::paint_named_band(ui, theme, band, fill, theme.realm_ink_on(fill), ("door", words), resp.hovered() || resp.has_focus(), resp.has_focus());
    if resp.clicked() {
        crate::gui::pages::avatar::enter_world(state, false);
    }
}
