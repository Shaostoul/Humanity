//! THE SHIPS OUT THERE IN THE VIEW (docs/design/ship-generator.md section 12): the words that say the ships in the sky are
//! made up, and the name of the one you look at. Both come from src/engine/far_ships.rs.

use egui::{Align2, Painter, Pos2, Rect, Stroke, Vec2};
use humanity_core::i18n::tf;

use super::text_shadowed;
use crate::gui::areas::world::FarShipLabel;
use crate::gui::model_view::load::thousands;
use crate::gui::theme::Theme;
use crate::gui::GuiState;

/// The ring round the ship you look at, and how far beside it its words stand, points.
const RING_R: f32 = 9.0;
const BESIDE: Vec2 = Vec2::new(16.0, -8.0);
const LINE_H: f32 = 15.0;
/// How far the mark stands over the hotbar.
const OVER_HOTBAR: f32 = 26.0;

pub(super) fn draw(painter: &Painter, theme: &Theme, state: &GuiState, screen: Rect) {
    if state.world.test_fleet_there == 0 {
        return;
    }
    let at = Pos2::new(screen.center().x, super::hotbar_top(screen) - OVER_HOTBAR);
    text_shadowed(painter, at, Align2::CENTER_BOTTOM, &mark_words(state.world.test_fleet_there), theme.font_size_small, theme.warning());
    if let Some(ship) = &state.world.far_ship {
        let middle = screen.min + Vec2::new(ship.place[0] * screen.width(), ship.place[1] * screen.height());
        painter.circle_stroke(middle, RING_R, Stroke::new(1.0, theme.accent()));
        for (i, line) in lines(ship).iter().enumerate() {
            let (size, color) = if i == 0 { (theme.font_size_body, theme.text_primary()) } else { (theme.font_size_small, theme.text_secondary()) };
            text_shadowed(painter, middle + BESIDE + Vec2::new(0.0, i as f32 * LINE_H), Align2::LEFT_TOP, line, size, color);
        }
    }
}

/// What the view says while made-up ships are in the sky: how many the list has, ours among them.
fn mark_words(count: u32) -> String {
    tf("hud.test_fleet_mark", &[("count", &thousands(count as usize))])
}

/// The ship's name and number, who is aboard, and how far off it is and what time they have.
fn lines(ship: &FarShipLabel) -> [String; 3] {
    let n = |x: u64| thousands(x as usize);
    let (h, m) = (ship.hour as u32, (ship.hour.fract() * 60.0) as u32);
    [
        tf("hud.far_ship_name", &[("name", &ship.name), ("number", &n(ship.number.into()))]),
        match ship.homes {
            0 => tf("hud.far_ship_disc", &[("people", &n(ship.people))]),
            homes => tf("hud.far_ship_aboard", &[("homes", &n(homes)), ("people", &n(ship.people))]),
        },
        tf("hud.far_ship_away", &[("km", &n(ship.km.round() as u64)), ("time", &format!("{h}:{m:02}"))]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ship_looked_at_is_named_with_who_is_aboard_and_how_far_it_is() {
        let ship = FarShipLabel { name: "UHS Quiet Harbor".into(), number: 48_213, homes: 12_450, people: 31_020, hour: 7.75, km: 1_234.4, place: [0.5, 0.5] };
        assert_eq!(lines(&ship), ["UHS Quiet Harbor, ship 48,213", "12,450 homes, 31,020 people", "1,234 km away, 7:45 aboard"]);
        let disc = FarShipLabel { homes: 0, people: 339, ..ship };
        assert_eq!(lines(&disc)[1], "A disc on its own, 339 people");
        assert_eq!(mark_words(115_668), "Test: the sky has 115,668 ships, all but ours made up");
    }
}
