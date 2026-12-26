//! The Dev page's card "Films of the ship" (2026-12-26): the camera flights of data/cinema/, each with a button to fly it and one to
//! film it. The engine reads the files and does what is asked (engine/flights.rs).

use egui::RichText;
use humanity_core::i18n::{t, t_dyn, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button};
use crate::gui::GuiState;

/// One flight, as the card shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct FlightRow {
    pub id: String,
    pub name: String,
    pub about: String,
    pub seconds: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FlightAsk {
    Play(String),
    Film(String),
}

#[derive(Debug, Default)]
pub struct FlightsCard {
    /// The files were read since the page was opened.
    pub read: bool,
    pub rows: Vec<FlightRow>,
    /// What is wrong with a file that does not read.
    pub wrong: Vec<String>,
    pub ask: Option<FlightAsk>,
    /// What became of the last one asked for.
    pub said: Option<String>,
}

pub fn draw_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let card = &mut state.world_dev.flights;
    widgets::card(ui, theme, |ui| {
        let small = |ui: &mut egui::Ui, words: &str| ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
        ui.label(RichText::new(t("dev.flights")).size(theme.font_size_body).strong().color(theme.text_primary()));
        small(ui, t("dev.flights_desc"));
        for row in &card.rows {
            ui.add_space(theme.spacing_sm);
            let name = tf("dev.flights_row", &[("name", &t_dyn(&row.name)), ("s", &format!("{:.0}", row.seconds))]);
            ui.label(RichText::new(name).size(theme.font_size_body).color(theme.text_primary()));
            small(ui, t_dyn(&row.about));
            ui.horizontal_wrapped(|ui| {
                ui.push_id(&row.id, |ui| {
                    if Button::primary(t("dev.flights_play")).hint("dev.flights_play_hint").show(ui, theme) {
                        card.ask = Some(FlightAsk::Play(row.id.clone()));
                    }
                    if Button::secondary(t("dev.flights_film")).hint("dev.flights_film_hint").show(ui, theme) {
                        card.ask = Some(FlightAsk::Film(row.id.clone()));
                    }
                });
            });
        }
        for line in card.wrong.iter().chain(&card.said) {
            small(ui, line);
        }
    });
}
