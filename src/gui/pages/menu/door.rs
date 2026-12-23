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
//! colour (the theme's `realm_door`, in Settings > Appearance under The four corners), the door in
//! whichever of the light or dark text colour stands out more on it (corners.rs `ink_on`).
//!
//! COST: one band, one small painted door and one click area, on frames the app draws anyway.

use egui::{Id, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use humanity_core::i18n::t;

use super::corners;
use crate::gui::navigation::Corner;
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::{hint::Hint, icons};
use crate::gui::GuiState;

/// The door's click area, by egui id.
const DOOR_ID: &str = "nav_door";

/// The door's band: wide enough for the door's square to stand inside its slant
/// (corners.rs `icon_band_width`, the chat button's too), along the outside of the bottom-left corner's
/// `section`.
pub fn band(ctx: &egui::Context, theme: &Theme, section: &[Pos2; 4]) -> [Pos2; 4] {
    corners::sliver(section, Corner::BottomLeft, corners::icon_band_width(ctx, theme))
}

/// Draw the door on `band` in the bottom bar's `ui`; a press goes into the world.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, band: &[Pos2; 4]) {
    let rect = corners::band_rect(band);
    let (at, pivot) = corners::hint_spot(ui.ctx(), theme, rect);
    let name = t("realm.door_label");
    let resp = em::named(ui.interact(rect, Id::unique(DOOR_ID), Sense::click()), true, None, name).called(name).hint_at(at, pivot, "realm.door_hint");
    paint(ui.painter(), theme, band, rect, resp.hovered() || resp.has_focus(), resp.has_focus());
    if resp.clicked() {
        crate::gui::pages::avatar::enter_world(state, false);
    }
}

/// The band: light pear, edged in its own colour (white under the pointer), the door in its middle
/// at the menu's icon size in the ink that stands out on it, and the keyboard's ring while it holds
/// the keyboard.
fn paint(p: &egui::Painter, theme: &Theme, band: &[Pos2; 4], rect: Rect, strong: bool, focused: bool) {
    let fill = theme.realm_door();
    p.add(corners::band_shape(theme, band, fill, strong));
    if focused {
        p.add(Shape::closed_line(band.to_vec(), Stroke::new(2.0, theme.border_focus())));
    }
    let ink = corners::ink_on(fill, theme.text_strong(), theme.text_on_accent());
    icons::paint_door(p, Rect::from_center_size(rect.center(), Vec2::splat(theme.nav_icon_size.min(rect.height()))), ink);
}
