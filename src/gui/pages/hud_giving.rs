//! AT THE CROSSHAIR FOR A THING THAT LIES THERE, AND WHILE ONE IS PUT DOWN (engine/giving.rs, 2026-12-23): what the Use key
//! does at it, under the crosshair where every prompt is, and a ring round the crosshair that fills while the key is held that
//! puts down what is in the hand. It fills once in half a second and is thin, so it is nothing like a flash.

use egui::{Align2, Painter, Pos2, Rect, Shape, Stroke, Vec2};

use crate::gui::areas::world::GivingView;
use crate::gui::theme::Theme;

const RING_R: f32 = 20.0;
const THICK: f32 = 3.0;
/// The whole ring in so many parts.
const PARTS: usize = 40;

/// The ring as far as `done`, 0 to 1, from the top, turning right.
fn ring(c: Pos2, done: f32) -> Vec<Pos2> {
    let done = done.clamp(0.0, 1.0);
    let n = (PARTS as f32 * done).ceil().max(1.0) as usize;
    let at = |i: usize| std::f32::consts::TAU * done * i as f32 / n as f32;
    (0..=n).map(|i| c + Vec2::new(at(i).sin(), -at(i).cos()) * RING_R).collect()
}

/// `taken`: the Use key does something else here, and only that is said.
pub(super) fn paint(painter: &Painter, theme: &Theme, screen: Rect, v: &GivingView, taken: bool) {
    let c = screen.center();
    if !v.prompt.is_empty() && !taken {
        super::text_shadowed(painter, Pos2::new(c.x, c.y + 22.0), Align2::CENTER_TOP, &v.prompt, 13.0, theme.accent());
    }
    if let Some(done) = v.held {
        for (colour, thick) in [(theme.bg_primary(), THICK + 3.0), (theme.accent(), THICK)] {
            painter.add(Shape::line(ring(c, done), Stroke::new(thick, colour)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE RING FILLS FROM THE TOP, TO THE RIGHT, and is whole when the thing is put down.
    #[test]
    fn the_ring_fills_from_the_top() {
        let c = Pos2::new(100.0, 100.0);
        let ends = |done: f32| { let r = ring(c, done); (r[0], r[r.len() - 1]) };
        let near = |a: Pos2, b: Pos2| (a - b).length() < 0.1;
        let top = Pos2::new(100.0, 100.0 - RING_R);
        assert!(near(ends(0.0).1, top) && near(ends(0.25).1, Pos2::new(100.0 + RING_R, 100.0)) && near(ends(1.0).1, top) && near(ends(0.5).0, top));
        assert!(ring(c, 0.7).iter().all(|p| ((*p - c).length() - RING_R).abs() < 0.1) && ring(c, 1.0).len() > PARTS);
    }
}
