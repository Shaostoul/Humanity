//! WHAT THE SCREEN SHOWS WHILE YOU PLAY (2027-01-01, docs/design/settings-page.md, section 7): the corner of the screen as it is
//! in the game, once for each way the survival bars can show, side by side to choose from. Drawn by the game's own pieces
//! (pages/hud.rs, pages/hud_look.rs) at their true size, so a card can never promise what the game does not show.

use egui::{Painter, Pos2, Rect, Ui};
use humanity_core::i18n::t;

use crate::config::HudVitals;
use crate::gui::pages::hud::{draw_vital_row, look, vital_rows};
use crate::gui::theme::Theme;
use crate::gui::widgets::lively::{self, Picture};
use crate::gui::widgets::picture_cards::{self, Card};
use crate::gui::widgets::named_rows;
use crate::gui::{GuiState, GuiVitals, HintDisplay};

/// The least and the most width of a card: wide enough for the bars at the size they have in the game.
const LEAST: f32 = 230.0;
const MOST: f32 = 300.0;

/// Somebody who is thirsty and otherwise well: each way shows something else of them.
fn somebody() -> GuiVitals {
    GuiVitals {
        satiation: 82.0,
        satiation_max: 100.0,
        hydration: 34.0,
        hydration_max: 100.0,
        energy: 71.0,
        energy_max: 100.0,
        oxygen: 100.0,
        oxygen_max: 100.0,
        body_temp_c: 37.0,
        waste: 20.0,
        waste_max: 100.0,
        breathing: true,
        sealed: true,
        ..Default::default()
    }
}

pub(crate) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    named_rows::heading(ui, theme, t("settings.gameplay.hud_vitals"));
    crate::gui::widgets::setting_hint(ui, theme, hint, t("settings.gameplay.hud_vitals_desc"));
    ui.add_space(theme.spacing_xs);
    let place = lively::shipped(&mut state.chat.image_cache, "gui/pictures/settings/places/garden.webp");
    let you = somebody();
    let screens = HudVitals::ALL.map(|mode| {
        let (place, you) = (&place, &you);
        move |painter: &Painter, rect: Rect| screen(painter, theme, rect, place, you, mode)
    });
    let cards: Vec<Card> = HudVitals::ALL
        .iter()
        .zip(&screens)
        .map(|(mode, screen)| Card { picture: Picture::Painted(screen), name: t(mode.label_key()), note: t(says(*mode)), tag: "", cost: "" })
        .collect();
    let mut chosen = HudVitals::ALL.iter().position(|m| *m == state.prefs.settings.hud_vitals).unwrap_or(0);
    if picture_cards::show(ui, theme, "settings_play_screen", LEAST, MOST, &cards, &mut chosen) {
        state.prefs.settings.hud_vitals = HudVitals::ALL[chosen];
        state.prefs.settings_dirty = true;
    }
}

fn says(mode: HudVitals) -> &'static str {
    match mode {
        HudVitals::Always => "settings.gameplay.hud_vitals_says.always",
        HudVitals::WhenLow => "settings.gameplay.hud_vitals_says.when_low",
        HudVitals::Off => "settings.gameplay.hud_vitals_says.off",
    }
}

/// The top left corner of the screen: the place, the health bar, and the bars this way shows.
fn screen(painter: &Painter, theme: &Theme, rect: Rect, place: &Picture, you: &GuiVitals, mode: HudVitals) {
    place.paint(painter, theme, rect, egui::CornerRadius::ZERO, 1.0);
    let at = rect.min + egui::vec2(12.0, 12.0);
    let under = look::health(painter, theme, at, 100.0, 100.0, 1920.0);
    let mut y = under + 6.0;
    for row in vital_rows(you, mode) {
        y = draw_vital_row(painter, theme, Pos2::new(at.x, y), &row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three pictures differ, as the three ways do in the game: all the needs, the one that runs low, none.
    ///
    /// Seen red 2027-01-01 with every gauge drawn whatever was chosen: six of them for the one that runs low.
    #[test]
    fn each_way_shows_something_else() {
        let rows = HudVitals::ALL.map(|mode| vital_rows(&somebody(), mode).iter().map(|r| r.label).collect::<Vec<_>>());
        assert!(rows[0].len() >= 6, "every need: {:?}", rows[0]);
        assert_eq!((rows[1].as_slice(), rows[2].len()), (&[t("hud.vital.water")][..], 0));
    }
}
