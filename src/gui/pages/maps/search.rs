//! FIND AND DIRECTIONS ABOARD (Maps increment 4, rung 1, 2026-12-20; docs/design/maps-zoom-to-anything.md,
//! "Increment 4: finding your way aboard"). The operator, 2026-12-19: "Then we could work on the map
//! for looking for people/places/things on the mother ship. Like a GPS or whatever we'd call it."
//!
//! Plain like a phone's maps: a Find box at the map's top left while you are aboard; what you type
//! lists what matches aboard (places, streets, homes by address, rooms, lifts, hangars, machines and
//! stores: `humanity_ship::finds`, from the ship's own data), the nearest first; choosing one flies
//! the map to it, shows its level, and draws Directions on the decks from where you stand, with the
//! distance and the minutes on foot (`humanity_ship::route`: through the ship's doors, along its
//! streets, round its walls and furniture). Where no walk reaches it yet (your home pod and the
//! hangars, on the deck below; rung 2 adds the lifts) it says so instead of drawing one.
//!
//! The website mirrors it in the ship plan's dialog (web/shared/ship-find.js), from the same lists
//! and ways written into data/maps/ship_find.json.

use egui::{Pos2, Rect, RichText, Shape, Stroke, Vec2};
use glam::{DVec3, Vec3};
use humanity_core::i18n::{t, tf};
use humanity_ship::finds::{self, Find, FindInputs, MOST_RESULTS};
use humanity_ship::route::{Goal, Ways, WALK_MPS};
use humanity_ship::ship_structure::ShipStructure;

use crate::gui::state_types::{MapDirections, MapsState};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, hint::Hint};
use crate::gui::GuiState;

use super::camera::{MapAnchor, MapProjector, MapScene};
use super::ship_view::{INSIDE_PITCH_RAD, INSIDE_VIEW_M};
use super::MapView;

/// The panel's widest, its top (under the follow row) and one row's height, px.
const PANEL_W: f32 = 300.0;
const PANEL_TOP: f32 = 38.0;
const ROW_H: f32 = 24.0;
/// Standing in no place's box (a doorway), you are at the nearest place this near, metres.
const NEAR_M: f32 = 2.0;
/// A walk shorter than this, metres, is no walk: you are there.
const ARRIVED_M: f32 = 2.0;
/// How far above its floor the route is drawn, metres: over the rooms' fills.
const ROUTE_LIFT_M: f64 = 0.06;

/// Whether Find shows: aboard, in the System view, at true scale.
pub(super) fn shown(maps: &MapsState) -> bool {
    maps.me.as_ref().is_some_and(|m| m.aboard) && maps.view == MapView::System && !maps.diagram
}

/// The panel's rows: the box, then the results, or the find chosen and its Directions.
fn rows(maps: &MapsState) -> f32 {
    let f = &maps.find;
    1.0 + match (&f.chosen, &f.directions) {
        (Some(_), Some(MapDirections::Walk { legs, .. })) => 3.0 + legs.len() as f32 * 0.8,
        (Some(_), Some(MapDirections::Not(_))) => 5.0,
        (Some(_), None) => 2.0,
        (None, _) if f.query.trim().is_empty() => 0.0,
        (None, _) => f.results.len().max(1) as f32,
    }
}

/// The panel's rectangle this frame, when it shows (the names keep off it).
pub(super) fn panel_rect(theme: &Theme, maps: &MapsState, canvas: Rect) -> Option<Rect> {
    let w = PANEL_W.min(canvas.width() * 0.35 - 16.0).max(180.0);
    shown(maps).then(|| Rect::from_min_size(canvas.min + Vec2::new(8.0, PANEL_TOP), Vec2::new(w, rows(maps) * ROW_H + theme.spacing_sm * 2.0)))
}

/// A distance as a person reads it: metres to a kilometre, then kilometres to one place, a half
/// rounded up (1.25 km reads "1.3 km"), as the website's `distanceWords` reads it. Not `{:.1}`,
/// which rounds a half to even ("1.2 km").
pub fn distance_words(m: f32) -> String {
    if m < 1000.0 {
        tf("maps.find.distance_m", &[("m", &(m.round() as i64))])
    } else {
        tf("maps.find.distance_km", &[("km", &format!("{:.1}", (m / 100.0).round() / 10.0))])
    }
}

/// A walk's length and its time on foot at `WALK_MPS`, rounded up to the minute.
pub fn walk_words(length_m: f32) -> String {
    let minutes = (length_m / WALK_MPS / 60.0).ceil() as i64;
    if minutes <= 1 {
        tf("maps.find.walk_short", &[("distance", &distance_words(length_m))])
    } else {
        tf("maps.find.walk", &[("distance", &distance_words(length_m)), ("minutes", &minutes)])
    }
}

/// THE WAY from `from` (where you stand, ship metres, on your floor) to `find`, over `ways`, the
/// ship's (kept while it stands: `refresh_ways`). The ways are left as they were found, but for the
/// navigation meshes the walk built, which are the ship's.
pub fn directions(ship: &ShipStructure, ways: &mut Ways, from: Vec3, find: &Find) -> MapDirections {
    let Some((place, at)) = find.goal.clone() else { return MapDirections::Not("maps.find.below") };
    let below = |id: &str| id.strip_prefix("zone:").and_then(humanity_ship::ring_plots::pod_plot).is_some();
    let Some(here) = ways.place_near(from, NEAR_M).filter(|&i| !below(&ways.places[i].id)) else { return MapDirections::Not("maps.find.not_on_deck") };
    let Some(there) = ways.place_index(&place) else { return MapDirections::Not("maps.find.no_way") };
    if find.whole_place && there == here {
        return MapDirections::Not("maps.find.arrived");
    }
    let mark = ways.mark();
    let goal = if find.whole_place { Goal::Place(there) } else { Goal::Node(ways.add_point(there, at)) };
    let you = ways.add_point(here, from);
    let route = ways.route(you, goal);
    ways.rewind(mark);
    match route {
        Some(r) if r.length_m < ARRIVED_M => MapDirections::Not("maps.find.arrived"),
        Some(r) => MapDirections::Walk {
            legs: r.legs.iter().map(|(p, m)| (finds::place_words(ship, &ways.places[*p].id), *m)).collect(),
            line: r.line,
            length_m: r.length_m,
        },
        None => MapDirections::Not("maps.find.no_way"),
    }
}

/// What can be found aboard, made for the ship as it stands (and kept while it stands, with reuse
/// on: the hash says when it changed).
fn refresh_list(state: &mut GuiState) {
    let Some(ship) = state.build.ship_structure.as_ref() else {
        state.tools.maps.find.list.clear();
        return;
    };
    let hash = ship.ship_hash();
    let find = &mut state.tools.maps.find;
    if humanity_core::reuse::enabled() && find.list_ship.as_deref() == Some(hash.as_str()) {
        return;
    }
    let data = humanity_core::storage::data_dir();
    let (things, _) = finds::ship_things(&data, ship);
    let hangars = finds::hangars(&data).unwrap_or_else(|e| {
        log::warn!("Find aboard: no hangars ({e})");
        Vec::new()
    });
    find.list = finds::finds(&FindInputs { ship, rooms: &state.world.room_bounds, things: &things, hangars: &hangars });
    find.list_ship = Some(hash);
}

/// The ship's ways (`humanity_ship::route`), for the ship as it stands: kept while its hash holds,
/// with the navigation meshes the walks so far have built, unless the Dev page's "turn off all
/// reuse" is on, when they are built again for every request (the reuse rule).
fn refresh_ways(state: &mut GuiState) {
    let Some(ship) = state.build.ship_structure.as_ref() else {
        state.tools.maps.find.ways = None;
        return;
    };
    let hash = ship.ship_hash();
    let find = &mut state.tools.maps.find;
    if humanity_core::reuse::enabled() && find.ways.is_some() && find.ways_ship.as_deref() == Some(hash.as_str()) {
        return;
    }
    let (_, prints) = finds::ship_things(&humanity_core::storage::data_dir(), ship);
    find.ways = Some(Ways::build(ship, &prints, &[]).0);
    find.ways_ship = Some(hash);
}

/// Your feet, ship metres: where you stand across the deck, on the floor of the level you are on.
fn your_feet(state: &GuiState) -> Option<Vec3> {
    let me = state.tools.maps.me.as_ref()?;
    let levels = state.build.ship_structure.as_ref().map(humanity_ship::levels::ship_levels)?;
    let floor = humanity_ship::levels::by_ordinal(&levels, me.level?)?.floor;
    Some(Vec3::new(me.you_ship_m.x as f32, floor, me.you_ship_m.z as f32))
}

/// CHOOSE a find: the map flies to it and shows its level, and Directions are worked out from where
/// you stand.
pub fn choose(state: &mut GuiState, find: Find) {
    let levels = state.build.ship_structure.as_ref().map(humanity_ship::levels::ship_levels).unwrap_or_default();
    let level = humanity_ship::levels::level_at(&levels, find.at.y + 0.1).map(|i| levels[i].ordinal);
    refresh_ways(state);
    let from = your_feet(state);
    let directions = match (state.build.ship_structure.as_ref(), state.tools.maps.find.ways.as_mut(), from) {
        (Some(ship), Some(ways), Some(from)) => directions(ship, ways, from, &find),
        _ => MapDirections::Not("maps.find.not_on_deck"),
    };
    let maps = &mut state.tools.maps;
    maps.level_pick = level;
    let me = maps.me.clone();
    let scene = MapScene::new(me.as_ref(), maps.sim_time_seconds, maps.live).with_diagram(maps.diagram);
    let at = DVec3::new(find.at.x as f64, find.at.y as f64, find.at.z as f64);
    maps.camera.fly_to(MapAnchor::Aboard(at), INSIDE_VIEW_M, INSIDE_PITCH_RAD, maps.camera.yaw, &scene);
    maps.find.directions = Some(directions);
    maps.find.chosen = Some(find);
}

/// Take the find chosen, its route and the search away.
pub fn clear(maps: &mut MapsState) {
    maps.find.query.clear();
    maps.find.results.clear();
    maps.find.chosen = None;
    maps.find.directions = None;
}

/// Search again for what is typed (the nearest to you first).
pub fn search(state: &mut GuiState) {
    refresh_list(state);
    let near = state.tools.maps.me.as_ref().map(|m| Vec3::new(m.you_ship_m.x as f32, m.you_ship_m.y as f32, m.you_ship_m.z as f32));
    let find = &mut state.tools.maps.find;
    find.results = finds::search(&find.list, &find.query, near, MOST_RESULTS).into_iter().cloned().collect();
}

/// THE PANEL: the Find box, then what it found, or the find chosen with its Directions and Clear.
pub(super) fn draw_panel(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, canvas: Rect) {
    let Some(rect) = panel_rect(theme, &state.tools.maps, canvas) else { return };
    ui.painter().rect(rect, theme.border_radius, theme.bg_panel().gamma_multiply(0.92), Stroke::new(theme.border_width, theme.border()), egui::StrokeKind::Inside);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(theme.spacing_sm)).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(rect);
    child.spacing_mut().item_spacing.y = 2.0;
    let mut typed = false;
    child.horizontal(|ui| {
        ui.label(RichText::new(t("maps.find.title")).strong().color(theme.text_primary())).hint("maps.find.box_hint");
        let field = ui
            .add_sized([ui.available_width(), ROW_H - 4.0], egui::TextEdit::singleline(&mut state.tools.maps.find.query).hint_text(t("maps.find.box")))
            .hint("maps.find.box_hint");
        typed = field.changed();
    });
    if typed {
        state.tools.maps.find.chosen = None;
        state.tools.maps.find.directions = None;
        search(state);
    }
    let maps = &state.tools.maps;
    if let (Some(find), Some(dirs)) = (maps.find.chosen.clone(), maps.find.directions.clone()) {
        draw_directions(&mut child, theme, state, &find, &dirs);
        return;
    }
    if maps.find.query.trim().is_empty() {
        return;
    }
    if maps.find.results.is_empty() {
        child.label(RichText::new(t("maps.find.none")).size(theme.font_size_small).color(theme.text_muted()));
        return;
    }
    let mut picked = None;
    for f in &maps.find.results {
        let label = format!("{}  \u{00B7}  {}", f.name, f.kind_words());
        if widgets::Button::ghost(&label).full_width().hint("maps.find.result_hint").show(&mut child, theme) {
            picked = Some(f.clone());
        }
    }
    if let Some(f) = picked {
        choose(state, f);
    }
}

/// The find chosen, its Directions (the walk's length, time and legs, or why there is none) and Clear.
fn draw_directions(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, find: &Find, dirs: &MapDirections) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(&find.name).strong().color(theme.text_primary()));
        ui.label(RichText::new(find.kind_words()).size(theme.font_size_small).color(theme.text_muted()));
    });
    ui.label(RichText::new(t("maps.find.directions")).strong().color(theme.accent())).hint("maps.find.directions_hint");
    match dirs {
        MapDirections::Walk { length_m, legs, .. } => {
            ui.label(RichText::new(walk_words(*length_m)).color(theme.text_primary()));
            for (place, m) in legs {
                let leg = tf("maps.find.leg", &[("place", place), ("distance", &distance_words(*m))]);
                ui.label(RichText::new(leg).size(theme.font_size_small).color(theme.text_secondary()));
            }
        }
        MapDirections::Not(key) => {
            ui.add(egui::Label::new(RichText::new(t(key)).size(theme.font_size_small).color(theme.text_secondary())).wrap());
        }
    }
    if widgets::Button::secondary(t("maps.find.clear")).hint("maps.find.clear_hint").show(ui, theme) {
        clear(&mut state.tools.maps);
    }
}

/// THE ROUTE on the decks, from where you stood to the find, and a pin where the find is.
pub(super) fn draw_route(paint: &egui::Painter, theme: &Theme, proj: &MapProjector, maps: &MapsState) {
    let (Some(me), Some(find)) = (maps.me.as_ref().filter(|_| shown(maps)), maps.find.chosen.as_ref()) else { return };
    let on_screen = |p: Vec3, lift: f64| proj.project(me.ship_to_world(DVec3::new(p.x as f64, p.y as f64 + lift, p.z as f64))).map(|(q, _)| q);
    if let Some(MapDirections::Walk { line, .. }) = &maps.find.directions {
        let pts: Vec<Pos2> = line.iter().filter_map(|p| on_screen(*p, ROUTE_LIFT_M)).collect();
        if pts.len() >= 2 {
            paint.add(Shape::line(pts.clone(), Stroke::new(7.0_f32, theme.bg_panel())));
            paint.add(Shape::line(pts, Stroke::new(4.0_f32, theme.accent())));
        }
    }
    if let Some(at) = on_screen(find.at, ROUTE_LIFT_M) {
        paint.circle_filled(at, 7.0, theme.accent());
        paint.circle_stroke(at, 10.0, Stroke::new(2.0_f32, theme.bg_panel()));
        super::labels::paint_with_halo(paint, theme, at + Vec2::new(12.0, -8.0), find.name.clone(), theme.map_label_size, theme.map_label());
    }
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
