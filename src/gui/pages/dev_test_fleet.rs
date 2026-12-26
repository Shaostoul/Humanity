//! THE TEST FLEET'S SWITCH on the Dev page (docs/design/ship-generator.md section 12): how many made-up ships are in the
//! sky, none, the first so many of the list, or all of it. Off as shipped, and off again each time the game starts.

use egui::RichText;
use humanity_core::i18n::{t, tf};

use crate::gui::areas::world::ALL_SHIPS;
use crate::gui::model_view::load::thousands;
use crate::gui::theme::Theme;
use crate::gui::widgets::view_toggle::{show_choices, Choice, Picture};
use crate::gui::{widgets, GuiState};

pub(crate) fn draw_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // What the file offers, read when the card is first drawn.
    let counts = state.world.test_fleet_counts.get_or_insert_with(|| humanity_ship::fleet::offered(&humanity_core::storage::data_dir())).clone();
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("dev.test_fleet")).size(theme.font_size_body).strong().color(theme.text_primary()));
        ui.label(RichText::new(t("dev.test_fleet_desc")).size(theme.font_size_small).color(theme.text_muted()));
        let failed = |ui: &mut egui::Ui, why: &str| {
            ui.label(RichText::new(tf("dev.test_fleet_failed", &[("why", &why)])).size(theme.font_size_small).color(theme.danger()));
        };
        let counts = match counts {
            Ok(counts) => counts,
            Err(why) => return failed(ui, &why),
        };
        let words: Vec<String> = counts.iter().map(|n| tf("dev.test_fleet_count", &[("count", &thousands(*n as usize))])).collect();
        let mut choices = vec![Choice { word: t("dev.test_fleet_off"), hint: "dev.test_fleet_off_hint", picture: Picture::None }];
        choices.extend(words.iter().map(|w| Choice { word: w, hint: "dev.test_fleet_count_hint", picture: Picture::None }));
        choices.push(Choice { word: t("dev.test_fleet_all"), hint: "dev.test_fleet_all_hint", picture: Picture::None });
        let numbers: Vec<u32> = [0].into_iter().chain(counts.iter().copied()).chain([ALL_SHIPS]).collect();
        let mut chosen = numbers.iter().position(|n| *n == state.world.test_fleet).unwrap_or(0);
        if show_choices(ui, theme, "dev_test_fleet", &choices, &mut chosen) {
            state.world.test_fleet = numbers[chosen];
        }
        if let Some(why) = &state.world.test_fleet_word {
            failed(ui, why);
        }
    });
}
