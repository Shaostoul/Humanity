//! The Solar System view's columns one at a time, where they do not fit side by side (2026-12-07).
//!
//! The view is three columns: the bodies (`body_list::draw_body_browser`), the map, and the chosen
//! body's details (`body_list::draw_body_details`). On a phone, upright or turned, they do not fit
//! side by side (since egui 0.35 a side panel is cut off at the room left for it instead of running
//! past it, widgets/one_pane.rs says more), so the page shows one at a time across the whole width,
//! with a row of buttons along the top naming each.

use crate::gui::theme::Theme;
use crate::gui::widgets::one_pane::{self, Pane};
use crate::gui::GuiState;

use super::body_list;

/// The columns' words and hints (keys).
const PANES: [Pane; 3] = [
    Pane { word: "maps.pane_bodies", hint: "maps.pane_bodies_hint" },
    Pane { word: "maps.pane_map", hint: "maps.pane_map_hint" },
    Pane { word: "maps.pane_details", hint: "maps.pane_details_hint" },
];

/// The narrowest each column can be read at side by side: the body browser, the map (its view
/// buttons and its time controls in one row) and the details (each panel's least width).
const COLUMNS: [f32; 3] = [220.0, 440.0, 260.0];

/// Where the three columns do not fit side by side, one at a time. `None` where they fit;
/// `Some(true)` when the bodies or the details took the page (it draws nothing more); `Some(false)`
/// when the map shows, without the columns beside it.
pub(super) fn one_at_a_time(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> Option<bool> {
    let pane = one_pane::chosen(ctx, theme, "maps", &PANES, &COLUMNS, 1)?;
    let margin = match pane {
        0 => theme.spacing_sm,
        2 => theme.spacing_md,
        _ => return Some(false),
    };
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(margin))
        .show(root, |ui| {
            if pane == 0 {
                body_list::draw_body_browser(ui, theme, state);
            } else {
                body_list::draw_body_details(ui, theme, state);
            }
        }));
    Some(true)
}
