//! THE LOWEST FLOOR ON THE MAP (2027-01-01, docs/design/ship-network.md step 1f): its halls, the roads in them, the lanes along the ship, the fire
//! walls with the yards' doors, and your own crates on their way. Drawn from the ship's own numbers (`humanity_ship::ways::lowest`) for
//! what is in view, since halls are no rooms of the ship's plan: a room there is a pod, a tram stop or the cargo hall.

use egui::{Pos2, Rect, Shape, Stroke, Vec2};
use glam::DVec3;
use humanity_ship::levels::ShipLevel;
use humanity_ship::ways::lowest::{Lowest, Side};
use humanity_ship::ways::plan::Ground;

use super::camera::MapProjector;
use super::labels::paint_with_halo;
use super::ship_view::{floor_hits, floor_quad};
use crate::gui::state_types::MapSelf;
use crate::gui::theme::Theme;
use crate::gui::widgets::label_placer::LabelPlacer;
use crate::gui::GuiState;
use humanity_core::i18n::{t, tf};

/// Coarser than this, metres to a pixel, the floor's parts are thinner than a line and it is left out.
const COARSEST_M: f64 = 2.5;
/// Finer than this its walls are drawn with their doors.
const WALLS_M: f64 = 0.6;

/// Whether `level` is the lowest floor's.
fn is_it(low: &Lowest, level: &ShipLevel) -> bool {
    f64::from(level.floor) <= low.y + 0.5 && f64::from(level.top) > low.y
}

/// What is in view of it, under the rooms.
pub(super) fn draw(paint: &egui::Painter, theme: &Theme, proj: &MapProjector, me: &MapSelf, low: &Lowest, level: &ShipLevel, floor: f64) {
    if !is_it(low, level) {
        return;
    }
    let Some(h) = floor_hits(proj, me, floor) else { return };
    let m_per_px = (h[1] - h[0]).length() / f64::from(proj.rect.width().max(1.0));
    if m_per_px > COARSEST_M {
        return;
    }
    let (x0, x1) = h.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.x), a.1.max(p.x)));
    let (z0, z1) = h.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.z), a.1.max(p.z)));
    let room = super::bodies::faded(theme.map_room_fill(), theme.map_room_fill_alpha.clamp(0.0, 1.0));
    let stroke = Stroke::new(1.5_f32, theme.map_room_edge());
    for n in low.floor.plate_at(z0)..=low.floor.plate_at(z1) {
        let z = low.floor.plate(n).z;
        for (what, x) in low.grounds(n, [x0, x1]) {
            let colour = match what {
                Ground::Hall => room,
                Ground::Yard => room.gamma_multiply(0.5),
                Ground::Road => super::bodies::faded(theme.map_room_edge(), 0.25),
            };
            if let Some(q) = floor_quad(proj, me, (x[0], z[0]), (x[1], z[1]), floor) {
                paint.add(Shape::convex_polygon(q.to_vec(), colour, Stroke::NONE));
            }
        }
        if m_per_px > WALLS_M {
            continue;
        }
        for (strip, _) in low.strips.iter().enumerate().filter(|(_, s)| s[1] > x0 && s[0] < x1) {
            for side in [Side::Fore, Side::Aft] {
                let at = |z: f64| proj.project(me.place_to_world(DVec3::new(low.wall_x(strip, side), floor, z))).map(|(p, _)| p);
                for [from, to] in low.wall_pieces(strip, side, n) {
                    if let (Some(p), Some(q)) = (at(from), at(to)) {
                        paint.line_segment([p, q], stroke);
                    }
                }
            }
        }
    }
}

/// The halls' numbers, as their walls say them, and the cargo hall's name: one on every plate, or close to one a block from farther off.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_names(paint: &egui::Painter, theme: &Theme, proj: &MapProjector, state: &GuiState, me: &MapSelf, low: &Lowest, level: &ShipLevel, floor: f64, placer: &mut LabelPlacer) {
    let Some(h) = floor_hits(proj, me, floor).filter(|_| is_it(low, level)) else { return };
    let m_per_px = (h[1] - h[0]).length() / f64::from(proj.rect.width().max(1.0));
    if m_per_px > COARSEST_M * 0.5 {
        return;
    }
    let (x0, x1) = h.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.x), a.1.max(p.x)));
    let (z0, z1) = h.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.z), a.1.max(p.z)));
    let cargo = state.tools.maps.find.list.iter().find(|f| f.id == "hall:cargo").map(|f| f.at);
    for n in (low.floor.plate_at(z0)..=low.floor.plate_at(z1)).filter(|n| m_per_px < WALLS_M || n.rem_euclid(low.floor.per()) == low.floor.per() - 1) {
        for (number, x) in low.names(n, [x0, x1], cargo) {
            let Some((p, _)) = proj.project(me.place_to_world(DVec3::new(x, floor, low.floor.plate(n).middle()))) else { continue };
            let words = number.map_or_else(|| t("carts.hall").to_string(), |k| tf("maps.hall", &[("n", &k)]));
            let size = paint.layout_no_wrap(words.clone(), egui::FontId::proportional(theme.map_label_size), theme.map_label()).size();
            if let Some(spot) = placer.place([Rect::from_center_size(p, size)]) {
                paint_with_halo(paint, theme, spot.min, words, theme.map_label_size, theme.map_label());
            }
        }
    }
}

/// Your own crates, over everything else on whatever level is shown: a small box, and its word.
pub(super) fn draw_crates(paint: &egui::Painter, theme: &Theme, proj: &MapProjector, state: &GuiState, me: &MapSelf, placer: &mut LabelPlacer) {
    for (at, word) in &state.world.your_crates {
        let Some((p, _)) = proj.project(me.place_to_world(at.as_dvec3())) else { continue };
        let b = Rect::from_center_size(p, Vec2::splat(11.0));
        paint.rect_filled(b, 2.0, theme.accent());
        paint.rect_stroke(b, 2.0, Stroke::new(1.5_f32, theme.map_label()), egui::StrokeKind::Outside);
        let words = t(word).to_string();
        let size = paint.layout_no_wrap(words.clone(), egui::FontId::proportional(theme.map_label_size), theme.map_label()).size();
        let spots = [Vec2::new(0.0, 15.0), Vec2::new(0.0, -15.0 - size.y)].map(|by| Rect::from_min_size(Pos2::new(p.x - size.x * 0.5, p.y + by.y - size.y * 0.25), size));
        if let Some(spot) = placer.place(spots.into_iter()) {
            paint_with_halo(paint, theme, spot.min, words, theme.map_label_size, theme.map_label());
        }
    }
}
