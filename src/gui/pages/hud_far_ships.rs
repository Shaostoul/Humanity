//! THE SHIPS OUT THERE IN THE VIEW (docs/design/ship-generator.md section 12): the words that say the ships in the sky are
//! made up, and the name of the one you look at. Both come from src/engine/far_ships.rs.

use egui::{Align2, Painter, Pos2, Rect, Stroke, Vec2};
use humanity_core::i18n::tf;

use super::text_shadowed;
use crate::gui::areas::world::FarShipLabel;
use crate::gui::model_view::load::thousands;
use crate::gui::theme::Theme;
use crate::gui::GuiState;

/// The ring round the ship you look at, at least so wide and so far outside its leaves, and how far beside the ring its words
/// stand, points; and how much of a line's own size it is to the next.
const RING_R: f32 = 9.0;
const ROUND: f32 = 4.0;
const BESIDE: f32 = 7.0;
const LINE: f32 = 1.35;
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
        let ring = ring_r(ship.reach * screen.height());
        painter.circle_stroke(middle, ring, Stroke::new(1.0, theme.accent()));
        let sizes = [theme.font_size_body, theme.font_size_small, theme.font_size_small];
        for (i, (line, down)) in lines(ship).iter().zip(tops(sizes)).enumerate() {
            let color = if i == 0 { theme.text_primary() } else { theme.text_secondary() };
            text_shadowed(painter, middle + Vec2::new(ring + BESIDE, down), Align2::LEFT_TOP, line, sizes[i], color);
        }
    }
}

/// The ring round a ship whose leaves reach `reach` points.
fn ring_r(reach: f32) -> f32 {
    (reach + ROUND).max(RING_R)
}

/// Where the lines' tops are, down from the ship's middle: each under the one before by that one's own size, all of them
/// level with the ship.
fn tops(sizes: [f32; 3]) -> [f32; 3] {
    let [a, b, c] = sizes.map(|s| s * LINE);
    let first = -(a + b + c) / 2.0;
    [first, first + a, first + a + b]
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
        let ship = FarShipLabel { name: "UHS Quiet Harbor".into(), number: 48_213, homes: 12_450, people: 31_020, hour: 7.75, km: 1_234.4, place: [0.5, 0.5], reach: 0.01 };
        assert_eq!(lines(&ship), ["UHS Quiet Harbor, ship 48,213", "12,450 homes, 31,020 people", "1,234 km away, 7:45 aboard"]);
        let disc = FarShipLabel { homes: 0, people: 339, ..ship };
        assert_eq!(lines(&disc)[1], "A disc on its own, 339 people");
        // No line runs into the one under it, whatever the sizes, and the ring goes round the leaves (first look, 2026-12-26).
        for sizes in [[16.0, 12.0, 12.0], [24.0, 18.0, 18.0]] {
            let t = tops(sizes);
            assert!((0..2).all(|i| t[i + 1] - t[i] >= sizes[i] * 1.2), "{t:?}");
            assert!((t[0] + t[2] + sizes[2] * LINE).abs() < 1e-3, "level with the ship: {t:?}");
        }
        assert_eq!((ring_r(0.0), ring_r(40.0)), (RING_R, 40.0 + ROUND));
        assert_eq!(mark_words(115_668), "Test: the sky has 115,668 ships, all but ours made up");
    }
}
