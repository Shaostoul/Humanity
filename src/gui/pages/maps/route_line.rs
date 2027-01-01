//! THE ROUTE'S LINE on the ship's decks (Maps increment 4; docs/design/maps-zoom-to-anything.md, "Increment
//! 4: finding your way aboard"): the way directions.rs found, drawn over the rooms, and a pin on the find.

use egui::{Pos2, Rect, Shape, Stroke, Vec2};
use glam::{DVec3, Vec3};

use crate::gui::state_types::{MapDirections, MapsState};
use crate::gui::theme::Theme;
use crate::gui::widgets::label_placer::LabelPlacer;

use super::camera::MapProjector;
use super::search::shown;

/// How far above its floor the route is drawn, metres: over the rooms' fills.
const ROUTE_LIFT_M: f64 = 0.06;

/// Where the chosen place's name stands from its pin.
const NAME_FROM_PIN: Vec2 = Vec2::new(12.0, -8.0);

/// The chosen place's pin and name (`draw_route`) keep their room, before the rooms are named: "The square" was written across "The town
/// centre" (GitHub issue 209; the website's twin: ship-find.js `boxes`).
pub(super) fn reserve_find(paint: &egui::Painter, theme: &Theme, proj: &MapProjector, maps: &MapsState, placer: &mut LabelPlacer) {
    let (Some(me), Some(find)) = (maps.me.as_ref().filter(|_| shown(maps)), maps.find.chosen.as_ref()) else { return };
    let Some((at, _)) = proj.project(me.place_to_world(DVec3::new(find.at.x as f64, find.at.y as f64 + ROUTE_LIFT_M, find.at.z as f64))) else { return };
    let name = paint.layout_no_wrap(find.name.clone(), egui::FontId::proportional(theme.map_label_size), theme.map_label()).size();
    placer.reserve_exact(Rect::from_center_size(at, Vec2::splat(22.0)));
    placer.reserve_exact(Rect::from_min_size(at + NAME_FROM_PIN, name));
}

/// THE ROUTE on the decks, from where you stood to the find, and a pin where the find is. The part of
/// it on the level shown is drawn full and the rest faint and thin, so a way that goes down in a lift
/// reads as going on below; with the whole ship shown it is all full.
pub(super) fn draw_route(paint: &egui::Painter, theme: &Theme, proj: &MapProjector, maps: &MapsState) {
    let (Some(me), Some(find)) = (maps.me.as_ref().filter(|_| shown(maps)), maps.find.chosen.as_ref()) else { return };
    let on_screen = |p: Vec3, lift: f64| proj.project(me.place_to_world(DVec3::new(p.x as f64, p.y as f64 + lift, p.z as f64))).map(|(q, _)| q);
    if let Some(MapDirections::Walk { line, .. }) = &maps.find.directions {
        let shown = super::ship_view::shown_level(maps);
        for (full, run) in route_runs(line, shown) {
            // Bent where the floor is.
            let run = me.floor.map_or(run.clone(), |(floor, _)| floor.over_joints(&run));
            let pts: Vec<Pos2> = run.iter().filter_map(|p| on_screen(*p, ROUTE_LIFT_M)).collect();
            if pts.len() < 2 {
                continue;
            }
            if full {
                paint.add(Shape::line(pts.clone(), Stroke::new(7.0_f32, theme.bg_panel())));
                paint.add(Shape::line(pts, Stroke::new(4.0_f32, theme.accent())));
            } else {
                paint.add(Shape::line(pts, Stroke::new(2.0_f32, theme.accent().gamma_multiply(0.45))));
            }
        }
    }
    if let Some(at) = on_screen(find.at, ROUTE_LIFT_M) {
        paint.circle_filled(at, 7.0, theme.accent());
        paint.circle_stroke(at, 10.0, Stroke::new(2.0_f32, theme.bg_panel()));
        super::labels::paint_with_halo(paint, theme, at + NAME_FROM_PIN, find.name.clone(), theme.map_label_size, theme.map_label());
    }
}

/// A route's line in runs, each with whether it is on the level `shown` (a stretch is when both its
/// ends are; with no level shown, the whole ship, every stretch is). Consecutive runs share the point
/// they meet at, so the line has no gap. The website's twin: ship-find.js `runs`.
pub(super) fn route_runs(line: &[(Vec3, i32)], shown: Option<i32>) -> Vec<(bool, Vec<Vec3>)> {
    let mut out: Vec<(bool, Vec<Vec3>)> = Vec::new();
    for w in line.windows(2) {
        let full = shown.is_none_or(|s| w[0].1 == s && w[1].1 == s);
        match out.last_mut() {
            Some((f, run)) if *f == full => run.push(w[1].0),
            _ => out.push((full, vec![w[0].0, w[1].0])),
        }
    }
    out
}
