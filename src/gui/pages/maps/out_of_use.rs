//! The parts of the ship that attackers hold, or left their nests in, on the ship view of the Map page (engine/attack_held.rs says
//! which): over the room, so that nobody walks in not knowing.

use egui::{Pos2, Rect, Shape, Stroke};

use crate::gui::areas::world::OutOfUse;
use crate::gui::theme::Theme;
use crate::gui::widgets::label_placer::LabelPlacer;

/// Those on the level whose floor is at `floor`, each filled and with its words. `quad` puts a rectangle of that floor on the
/// canvas. Which words were drawn.
pub(super) fn draw(paint: &egui::Painter, theme: &Theme, placer: &mut LabelPlacer, all: &[OutOfUse], floor: f32, quad: impl Fn((f64, f64), (f64, f64)) -> Option<[Pos2; 4]>) -> Vec<String> {
    let mut said = Vec::new();
    for o in all.iter().filter(|o| (o.floor - floor).abs() < 1.5) {
        let [min, max] = [o.from, o.to].map(|p| (f64::from(p[0]), f64::from(p[1])));
        let Some(q) = quad(min, max) else { continue };
        let color = if o.theirs { theme.danger() } else { theme.warning() };
        paint.add(Shape::convex_polygon(q.to_vec(), super::bodies::faded(color, theme.map_room_fill_alpha), Stroke::new(2.0_f32, color)));
        let galley = paint.layout_no_wrap(o.says.clone(), egui::FontId::proportional(theme.map_label_size), color);
        let middle = |n: fn(&Pos2) -> f32| q.iter().map(n).sum::<f32>() / 4.0;
        let under = Pos2::new(middle(|p| p.x), middle(|p| p.y) + galley.size().y);
        if let Some(spot) = placer.place(std::iter::once(Rect::from_center_size(under, galley.size()))) {
            super::labels::paint_with_halo(paint, theme, spot.min, o.says.clone(), theme.map_label_size, color);
            said.push(o.says.clone());
        }
    }
    said
}
