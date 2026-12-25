//! AT THE CROSSHAIR FOR A THING THAT LIES THERE, AND WHILE ONE IS PUT DOWN (engine/giving.rs, 2026-12-23): what the Use key
//! does at it, under the crosshair where every prompt is, and a ring round the crosshair that fills while the key is held that
//! puts down what is in the hand; and a line of what somebody holds out to this person. The ring fills once in half a second and is thin, so it is nothing like a flash.

use egui::{Align2, Painter, Pos2, Rect, Shape, Stroke, Vec2};

use crate::gui::areas::world::GivingView;
use crate::gui::theme::Theme;
use crate::gui::GuiState;
use humanity_core::i18n::{t, tf};

const RING_R: f32 = 20.0;
const THICK: f32 = 3.0;
/// The whole ring in so many parts.
const PARTS: usize = 40;

/// How an item is: a worn tool's uses, its grade, how a dish or a jar is. For whoever is about to have it.
pub(crate) fn how_it_is(state: &GuiState, id: &str, wear: u32, quality: u8) -> Option<String> {
    let known = state.prefs.item_registry.items.get(id)?;
    let grades = &state.world_dev.quality_levels;
    let full = grades.durability(known.durability, quality);
    let uses = (full > 0).then(|| tf("giving.uses_left", &[("left", &full.saturating_sub(wear)), ("full", &full)]));
    let grade = grades.name(humanity_systems::cooking::craft_grade(id, quality)).map(str::to_string);
    let dish = crate::gui::pages::cooking_panel::dish_words(id, quality);
    let kept = crate::gui::pages::preserving_panel::state_words(id, quality).map(|(words, _)| words);
    let all: Vec<String> = [uses, grade, dish, kept].into_iter().flatten().collect();
    (!all.is_empty()).then(|| all.join(t("common.list_separator")))
}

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
    // Under the prompt, whatever the Use key does here.
    if !v.offer.is_empty() {
        super::text_shadowed(painter, Pos2::new(c.x, c.y + 48.0), Align2::CENTER_TOP, &v.offer, 13.0, theme.text_primary());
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

    /// WHAT SOMEBODY HOLDS OUT IS READ whatever the Use key does here, and the prompt only when the key is this one's.
    ///
    /// RED 2026-12-23 with the offer hides with the prompt.
    #[test]
    fn what_is_held_out_is_read() {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        let v = GivingView { prompt: "Give Ben something".into(), offer: "Ada holds out a rope".into(), ..Default::default() };
        for taken in [false, true] {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))), ..Default::default() };
            let out = ctx.run_pass(input, |ctx| paint(&ctx.debug_painter(), &theme, ctx.content_rect(), &v, taken));
            let at = |words: &str| crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).map(|f| f.rect.top());
            assert!(at("Ada holds out").is_some_and(|y| at("Give Ben").is_none_or(|p| p + 13.0 < y)) && at("Give Ben").is_some() != taken, "{taken}");
        }
    }

    /// THE RING FILLS FROM THE TOP, TO THE RIGHT, and is whole when the thing is put down.
    ///
    /// RED 2026-12-23 with the ring fills the other way.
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
