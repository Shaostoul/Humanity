//! The Solar System map's top row: Back to me or Stop following, and Open where I left it (Maps
//! increment 1; out of `controls.rs` 2026-12-25).

use egui::{Rect, RichText, Vec2};
use humanity_core::i18n::t;

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;

use super::camera::MapScene;

/// The follow row's usual height, and how far its buttons may stand below it with nothing under them
/// (the layers' buttons start 4 points lower).
const ROW_H: f32 = 24.0;
const ROW_OVER: f32 = 4.0;

/// The follow row across the canvas's top. Returns the canvas the rows under it are placed on: the
/// same one, its top moved down by as much as this row came out taller than its usual height (its
/// words on two lines), so nothing is drawn over it. (BUG-762: it left 300 points free on the
/// right for a readout that is gone, so with large text "Open where I left it" ran over the layers'
/// buttons.)
pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, rect: Rect) -> Rect {
    let row = Rect::from_min_size(rect.min + Vec2::new(8.0, 8.0), Vec2::new((rect.width() - 16.0).max(200.0), ROW_H));
    let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let me = state.tools.maps.me.clone();
    let scene = MapScene::new(me.as_ref(), state.tools.maps.sim_time_seconds, state.tools.maps.live).with_diagram(state.tools.maps.diagram);
    if me.as_ref().is_some_and(|m| m.world_loaded) {
        if state.tools.maps.camera.follows_me() {
            ui.label(RichText::new(t("maps.follow.on")).size(theme.font_size_small).color(theme.accent()).strong());
            if widgets::Button::secondary(t("maps.follow.stop"))
                .tooltip(t("maps.follow.stop_hint"))
                .show(&mut ui, theme)
            {
                state.tools.maps.camera.unfollow(&scene);
            }
        } else if widgets::Button::primary(t("maps.follow.back"))
            .tooltip(t("maps.follow.back_hint"))
            .show(&mut ui, theme)
        {
            super::ship_view::back_to_me(&mut state.tools.maps);
        }
    }
    let left = &mut state.prefs.settings.maps_open_where_left;
    if widgets::with_hint(&mut ui, "maps.follow.open_where_left_hint", |ui| widgets::toggle_beside(ui, theme, t("maps.follow.open_where_left"), left)) {
        state.prefs.settings_dirty = true;
    }
    let taller = (ui.min_rect().bottom() - row.bottom() - ROW_OVER).max(0.0);
    rect.with_min_y(rect.top() + taller)
}
