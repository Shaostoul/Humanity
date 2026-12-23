//! THE MARK AT THE EDGE OF THE SCREEN (how a hit feels, 2026-12-23; docs/design/alien-invasions.md,
//! section 14): a short bar towards where a blow, a broken door or a heavy step came from, so nobody
//! needs to hear which side it was on. It fades and never blinks, and it is small, well under the size
//! at which a flash can do harm. Ahead it stands under the compass and whatever card is up there, behind
//! it stands over the hotbar: in the game, right at the edge, it hid them both.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke};

use crate::gui::areas::world::HitMark;
use crate::gui::theme::Theme;

/// How far in from the edge it stands: at the sides, and behind, over the hotbar and the line above it.
const IN: f32 = 30.0;
const IN_BEHIND: f32 = 100.0;
/// The foot of the compass and the movement line, from the top; and how far under them, or under a card, it stands.
const COMPASS: f32 = 56.0;
const GAP: f32 = 16.0;
/// It never comes nearer to the middle than this share of the screen's height.
const NEAR: f32 = 0.12;
/// How thick it is, and half its length as a turn, radians.
const THICK: f32 = 9.0;
const HALF: f32 = 0.16;
const PARTS: usize = 12;

/// Where round the edge a bearing is: 0 at the top (ahead), turning right. `card` is the foot of the lowest
/// card at the top of the screen, when one is up.
pub(crate) fn place(screen: Rect, card: Option<f32>, bearing: f32) -> Pos2 {
    let c = screen.center();
    let up = c.y - card.unwrap_or(screen.top() + COMPASS) - GAP;
    let tall = if bearing.cos() > 0.0 { up } else { screen.height() * 0.5 - IN_BEHIND };
    Pos2::new(c.x + bearing.sin() * (screen.width() * 0.5 - IN), c.y - bearing.cos() * tall.max(screen.height() * NEAR))
}

pub(crate) fn paint(painter: &Painter, theme: &Theme, screen: Rect, card: Option<f32>, marks: &[HitMark]) {
    for m in marks {
        let along: Vec<Pos2> = (0..=PARTS).map(|i| place(screen, card, m.bearing + HALF * (i as f32 / PARTS as f32 * 2.0 - 1.0))).collect();
        let colour = if m.hit { theme.warning() } else { theme.text_secondary() };
        // Dark behind it, so it is seen on any wall.
        for (colour, thick) in [(theme.bg_primary(), THICK + 4.0), (colour, THICK)] {
            let colour: Color32 = colour.gamma_multiply(m.strength.clamp(0.0, 1.0));
            painter.add(Shape::line(along.clone(), Stroke::new(thick, colour)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE MARK IS ON THE SIDE IT CAME FROM: ahead over the crosshair, right at the right, behind under
    /// it, and always on the screen.
    /// RED 2026-12-23 with left and right changed over.
    #[test]
    fn the_mark_is_on_the_side_it_came_from() {
        let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 720.0));
        let quarter = std::f32::consts::FRAC_PI_2;
        let c = screen.center();
        let place = |bearing| place(screen, None, bearing);
        assert!(place(0.0).y < 80.0 && place(quarter).x > 1220.0 && place(-quarter).x < 60.0 && place(2.0 * quarter).y > 600.0);
        assert!(place(0.4).x > c.x && place(0.4).y < c.y);
        for i in 0..64 {
            assert!(screen.shrink(THICK).contains(place(i as f32 * 0.1)));
        }
    }

    /// THE MARK HIDES NOTHING ONE READS: it stands under the compass and the movement line, under a card
    /// that is up at the top, and over the hotbar with the line above it, on a small window and on a
    /// large one; and it never comes over what one aims at.
    /// RED 2026-12-23 as it was in the game: 30 in from every edge, right over the compass.
    #[test]
    fn the_mark_hides_nothing_one_reads() {
        for size in [egui::vec2(1280.0, 720.0), egui::vec2(2560.0, 1387.0)] {
            let screen = Rect::from_min_size(Pos2::ZERO, size);
            for card in [None, Some(130.0), Some(207.0), Some(290.0)] {
                for i in 0..64 {
                    let p = place(screen, card, i as f32 * 0.1);
                    let ahead = (i as f32 * 0.1).cos() > 1.0 - HALF * HALF;
                    // On a small window with two cards up it stands on the lower one, sooner than on the crosshair.
                    if ahead && card.unwrap_or(0.0) < screen.center().y - size.y * NEAR - GAP {
                        assert!(p.y - THICK > card.unwrap_or(54.0), "{size:?} {card:?}: {p:?}");
                    }
                    assert!(p.y + THICK < size.y - 82.0, "{size:?}: {p:?} is over the hotbar");
                    assert!(p.distance(screen.center()) > size.y * NEAR * 0.99, "{size:?} {card:?}: {p:?} is over what one aims at");
                }
            }
        }
    }
}
