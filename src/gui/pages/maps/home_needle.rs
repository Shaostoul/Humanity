//! THE NEEDLE THAT POINTS HOME (docs/design/home-needle.md, rung 1, 2026-12-31): whenever Earth is out of the Solar System's or the
//! Galaxy's picture, a small needle in clear blue at the edge points to it, with how far it is from the middle of the map and
//! how long light takes from there. A press goes there. The operator, 2026-12-29: "Like Earth can be our true north."
//!
//! Not drawn close to the ship: a ring turns once in 97 s, and the map turns with it there.

use egui::{Color32, FontId, Galley, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};
use glam::DVec3;
use humanity_core::i18n::{labelled, tf};

use super::camera::{MapProjector, MapScene};
use super::{numbers, you_layer};
use crate::gui::state_types::MapsState;
use crate::gui::theme::Theme;
use crate::gui::widgets::label_placer::LabelPlacer;
use crate::gui::widgets::{floating_card, Hint};

/// Metres in a light year (a Julian year at the speed of light), and light's metres a second.
pub(super) const M_PER_LY: f64 = 9_460_730_472_580_800.0;
const LIGHT_MPS: f64 = 299_792_458.0;
/// The needle's length and half its width, and how far it steps in to clear what stands at the edge, points.
const LONG: f32 = 18.0;
const HALF: f32 = 5.5;
const STEP: f32 = 6.0;

/// Which way `at`, a ball `radius` big, lies out of the picture: to the right and down, one long. None while any of it is in it.
pub(super) fn way_to(proj: &MapProjector, at: DVec3, radius: f64) -> Option<Vec2> {
    let (pose, off) = (&proj.pose, at - proj.pose.eye);
    let far = off.length();
    if far <= radius {
        return None;
    }
    let along = (off.dot(pose.forward) / far).clamp(-1.0, 1.0);
    // Straight behind the eye there is no nearer way round: downwards, then.
    let side = (off / far - pose.forward * along).try_normalize().unwrap_or(-pose.up);
    let way = Vec2::new(side.dot(pose.right) as f32, -side.dot(pose.up) as f32).normalized();
    // Its side toward the middle of the picture, as far off the middle as it is seen.
    let off_middle = along.acos() - (radius / far).asin();
    let in_it = off_middle <= 0.0 || (off_middle < 1.5 && proj.rect.contains(proj.rect.center() + way * proj.radius_px(off_middle.tan(), 1.0)));
    (!in_it).then_some(way)
}

/// How far `m` metres are, in words: in kilometers, and in light years between the stars.
pub(super) fn far_words(m: f64) -> String {
    let ly = m / M_PER_LY;
    match ly {
        l if l >= 10.0 => tf("maps.needle.light_years", &[("n", &format!("{l:.0}"))]),
        l if l >= 0.1 => tf("maps.needle.light_years", &[("n", &format!("{l:.1}"))]),
        l if l >= 0.01 => tf("maps.needle.light_years", &[("n", &format!("{l:.2}"))]),
        _ => numbers::format_km(m / 1000.0),
    }
}

/// How long light takes over `m` metres, in the longest unit that gives more than one of it.
pub(super) fn light_words(m: f64) -> String {
    let s = m / LIGHT_MPS;
    let n = |x: f64| if x < 10.0 { format!("{x:.1}") } else { format!("{x:.0}") };
    match s {
        s if s < 60.0 => tf("maps.needle.light_seconds", &[("n", &n(s))]),
        s if s < 3600.0 => tf("maps.needle.light_minutes", &[("n", &n(s / 60.0))]),
        s if s < 86_400.0 => tf("maps.needle.light_hours", &[("n", &n(s / 3600.0))]),
        s if s < 31_557_600.0 => tf("maps.needle.light_days", &[("n", &n(s / 86_400.0))]),
        s => tf("maps.needle.light_ages", &[("n", &n(s / 31_557_600.0))]),
    }
}

/// The needle as it stands this frame.
pub(super) struct Needle {
    tip: Pos2,
    way: Vec2,
    words: std::sync::Arc<Galley>,
    /// Where its words stand, and all of it.
    at: Pos2,
    pub(super) block: Rect,
}

impl Needle {
    /// Laid out at the edge of `room` on the side `way` points, and further in where something of `taken` stands. `far_m`: how far
    /// Earth is, when the map's own distances are true.
    pub(super) fn lay_out(paint: &Painter, theme: &Theme, room: Rect, way: Vec2, far_m: Option<f64>, taken: &[Rect]) -> Self {
        let name = numbers::body_name("earth");
        let text = far_m.map_or(name.clone(), |m| format!("{}\n{}", labelled(&name, far_words(m)), light_words(m)));
        let words = paint.layout_no_wrap(text, FontId::proportional(theme.font_size_small), theme.text_primary());
        let half = 0.5 * words.size();
        // The ray from the middle to the edge; the words stand behind the needle on it, wholly in the room.
        let (middle, reach) = (room.center(), 0.5 * room.size());
        let edge = (reach.x / way.x.abs().max(1e-6)).min(reach.y / way.y.abs().max(1e-6));
        let stand = |in_by: f32| {
            let tip = middle + way * (edge - in_by);
            let back = tip - way * (LONG + 6.0);
            let centre = back - way * (way.x.abs() * half.x + way.y.abs() * half.y);
            let centre = centre.min(room.max - half).max(room.min + half);
            (tip, centre, Rect::from_center_size(centre, 2.0 * half).union(Rect::from_center_size(tip - way * 0.5 * LONG, Vec2::splat(LONG))))
        };
        let clear = |block: &Rect| !taken.iter().any(|r| r.expand(4.0).intersects(*block));
        let steps = (0.6 * edge / STEP) as usize;
        let (tip, centre, block) = (0..steps).map(|i| stand(i as f32 * STEP)).find(|s| clear(&s.2)).unwrap_or_else(|| stand(0.0));
        Self { tip, way, words, at: centre - half, block }
    }

    /// Drawn; a press takes the map to Earth.
    pub(super) fn show_to_earth(self, ui: &mut Ui, theme: &Theme, focus: &mut Option<String>) {
        if self.show(ui, theme) {
            *focus = Some("earth".into());
        }
    }

    /// Drawn, over the map. True when it was pressed.
    pub(super) fn show(self, ui: &mut Ui, theme: &Theme) -> bool {
        let pressed = ui.interact(self.block, egui::Id::unique("maps_home_needle"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).hint("maps.needle.hint");
        pressed.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, self.words.text()));
        let paint = ui.painter();
        let (base, across) = (self.tip - self.way * LONG, Vec2::new(-self.way.y, self.way.x) * HALF);
        paint.add(Shape::convex_polygon(vec![self.tip, base + across, base - across], theme.info(), Stroke::new(1.0_f32, theme.map_label_halo())));
        for d in [Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(0.0, -1.0), Vec2::new(0.0, 1.0)] {
            paint.galley_with_override_text_color(self.at + d, self.words.clone(), theme.map_label_halo());
        }
        let words: Color32 = if pressed.hovered() { theme.accent() } else { theme.text_primary() };
        paint.galley_with_override_text_color(self.at, self.words, words);
        pressed.clicked()
    }
}

/// The needle of the solar system, laid out while Earth is out of the picture, under the switches and the credit at the top and
/// clear of the readouts (`taken`) and the Find panel; its room is taken from `placer`. None near the ship, which turns.
#[allow(clippy::too_many_arguments)]
pub(super) fn to_earth(ui: &Ui, paint: &Painter, theme: &Theme, rect: Rect, (proj, scene): (&MapProjector, &MapScene), maps: &MapsState, mut taken: Vec<Rect>, placer: &mut LabelPlacer) -> Option<Needle> {
    if you_layer::near_the_ship(maps) {
        return None;
    }
    let (at, radius) = (scene.body_m("earth")?, scene.radius_m(humanity_core::cosmos::find_body("earth")?));
    let way = way_to(proj, at, radius)?;
    let room = Rect::from_min_max(rect.min + Vec2::new(10.0, 104.0), rect.max - Vec2::splat(10.0));
    taken.extend(floating_card::drawn_rect(ui.ctx(), super::search::CARD));
    let far_m = (!maps.diagram).then(|| ((at - proj.pose.look_at).length() - radius).max(0.0));
    let needle = Needle::lay_out(paint, theme, room, way, far_m, &taken);
    placer.reserve(needle.block);
    Some(needle)
}

#[cfg(test)]
#[path = "home_needle_tests.rs"]
pub(super) mod tests;
