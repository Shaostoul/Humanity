//! THE LEVEL PICKER (Maps increment 3, docs/design/maps-zoom-to-anything.md 5.7): a column of
//! buttons, one per level of a place with more than one, listed TOP TO BOTTOM as a building's
//! directory and a lift's panel list them, with the level you are on marked, the level shown
//! highlighted, and "Whole" for no level (the place as a whole, nothing cut away).
//!
//! The pattern is the indoor map's (Google Maps' `IndoorBuilding`: levels "are in 'display
//! order' from top to bottom", an active level and a default level; the Indoor Mapping Data
//! Format's Level, OGC 20-094, with its `ordinal` and `short_name`), and one widget serves every
//! multi-level place the map shows: a ship's levels today, a home's floors, a building's floors
//! on Earth, basements and caves when the map reaches them (increment 7).
//!
//! The rows are worked out by `picker_rows` (pure, tested); `show` draws them. The web twin is
//! `web/shared/level-picker.js`, whose `pickerRows` is the same rule.

use egui::{Pos2, RichText};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, floating_card};

/// One level as the picker is given it: its stacking position (higher is up), its short name
/// on the button ("2", "B1") and its full name in the tooltip ("Storey 2").
#[derive(Debug, Clone, PartialEq)]
pub struct PickerLevel {
    pub ordinal: i32,
    pub short: String,
    pub name: String,
}

/// One row of the picker, top to bottom: a level (its ordinal) or Whole (None).
#[derive(Debug, Clone, PartialEq)]
pub struct PickerRow {
    pub ordinal: Option<i32>,
    pub label: String,
    pub tooltip: String,
    /// The level shown (or Whole, when none is).
    pub selected: bool,
    /// The level you are on.
    pub you: bool,
}

/// The picker's rows: the levels from the top one down (whatever order they come in), then
/// Whole. `you` is the ordinal of the level you are on, `shown` the one shown (None: Whole).
pub fn picker_rows(levels: &[PickerLevel], you: Option<i32>, shown: Option<i32>) -> Vec<PickerRow> {
    let mut sorted: Vec<&PickerLevel> = levels.iter().collect();
    sorted.sort_by(|a, b| b.ordinal.cmp(&a.ordinal));
    let mut rows: Vec<PickerRow> = sorted
        .into_iter()
        .map(|l| {
            let you_here = you == Some(l.ordinal);
            PickerRow {
                ordinal: Some(l.ordinal),
                label: if you_here { tf("level_picker.you", &[("level", &l.short)]) } else { l.short.clone() },
                tooltip: if you_here { tf("level_picker.you_hint", &[("level", &l.name)]) } else { l.name.clone() },
                selected: shown == Some(l.ordinal),
                you: you_here,
            }
        })
        .collect();
    rows.push(PickerRow {
        ordinal: None,
        label: t("level_picker.whole").to_string(),
        tooltip: t("level_picker.whole_hint").to_string(),
        selected: shown.is_none(),
        you: false,
    });
    rows
}

/// What a click on the picker asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PickerClick {
    /// Show this level (an ordinal), or the whole place (None).
    Level(Option<i32>),
    /// The straight-down plan on or off.
    Plan(bool),
}

/// The column's width, points.
pub const PICKER_WIDTH: f32 = 112.0;

/// The column's card (`floating_card::drawn_rect` says where it stands, for the names to keep off it).
pub const CARD: &str = "level_picker";

/// Draw the picker with its top-right corner at `top_right`: a "Plan" switch, then the rows.
/// Returns the click, if any.
pub fn show(ui: &mut egui::Ui, theme: &Theme, top_right: Pos2, title: &str, rows: &[PickerRow], plan: bool) -> Option<PickerClick> {
    let at = Pos2::new(top_right.x - PICKER_WIDTH, top_right.y);
    floating_card::show(ui, theme, CARD, at, PICKER_WIDTH, |ui| {
        let mut click = None;
        ui.label(RichText::new(title).size(theme.font_size_small).color(theme.text_secondary()).strong());
        let plan_label = if plan { t("level_picker.plan_on") } else { t("level_picker.plan_off") };
        if widgets::Button::secondary(plan_label).active(plan).tooltip(t("level_picker.plan_hint")).show(ui, theme) {
            click = Some(PickerClick::Plan(!plan));
        }
        for row in rows {
            let button = if row.you { widgets::Button::primary(&row.label) } else { widgets::Button::secondary(&row.label) };
            if button.active(row.selected).tooltip(&row.tooltip).show(ui, theme) {
                click = Some(PickerClick::Level(row.ordinal));
            }
        }
        click
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(ordinal: i32) -> PickerLevel {
        PickerLevel { ordinal, short: humanity_ship::levels::ShipLevel { ordinal, floor: 0.0, top: 0.0 }.short_name(), name: humanity_ship::levels::level_name(ordinal) }
    }

    /// The rows read top to bottom (the highest level first, then down to the basements, then
    /// Whole), the level you are on marked "you", the level shown selected, and Whole selected
    /// when no level is.
    ///
    /// Seen red 2026-10-22 with the levels left in the order given (bottom up): left
    /// `[Some(-1), Some(0), Some(1), None]`, right `[Some(1), Some(0), Some(-1), None]`.
    #[test]
    fn the_rows_read_top_to_bottom_with_you_marked() {
        let levels = [level(-1), level(0), level(1)];
        let rows = picker_rows(&levels, Some(0), Some(1));
        let order: Vec<Option<i32>> = rows.iter().map(|r| r.ordinal).collect();
        assert_eq!(order, vec![Some(1), Some(0), Some(-1), None]);
        assert_eq!(rows[0].label, "2");
        assert!(rows[0].selected && !rows[3].selected, "the level shown is selected, Whole is not");
        assert_eq!((rows[1].label.as_str(), rows[1].you), ("1  · you", true));
        assert_eq!(rows[1].tooltip, "Storey 1 (ground) (you are on this level)");
        assert_eq!(rows[2].label, "B1");
        let whole = picker_rows(&levels, None, None);
        assert!(whole.last().is_some_and(|r| r.selected && r.ordinal.is_none()), "with no level shown, Whole is selected");
        assert!(whole.iter().all(|r| !r.you), "nobody is marked when you are on no level");
    }

    /// THE CARD HOLDS EVERY BUTTON, "Whole" at its foot among them, however long the ship's name is.
    ///
    /// Seen red 2026-12-22 with the card 165 points tall whatever is in it: "UHS Mothership", the last
    /// button 200 to 228 points down, the card ending at 225.
    #[test]
    fn every_level_and_whole_are_inside_the_card() {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let screen = egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(700.0, 700.0));
        let rows = picker_rows(&[level(-1), level(0), level(1)], Some(0), Some(0));
        for title in ["UHS Mothership", "A ship with a name of three lines"] {
            let out = ctx.run_pass(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ctx| {
                ctx.root_ui(|ui| { show(ui, &theme, Pos2::new(690.0, 60.0), title, &rows, true); });
            });
            assert_eq!(floating_card::not_whole(&ctx, &out, CARD), Vec::<String>::new(), "{title}");
        }
    }
}
