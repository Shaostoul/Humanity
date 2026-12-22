//! FIND AND DIRECTIONS ABOARD (Maps increment 4, rungs 1 and 2, 2026-12-20; docs/design/maps-zoom-to-anything.md,
//! "Increment 4: finding your way aboard"). The operator, 2026-12-19: "Then we could work on the map
//! for looking for people/places/things on the mother ship. Like a GPS or whatever we'd call it."
//!
//! Plain like a phone's maps: a Find box at the map's top left while you are aboard; what you type
//! lists what matches aboard (places, streets, homes by address, rooms, lifts, hangars, machines and
//! stores: `humanity_ship::finds`, from the ship's own data), the nearest first; choosing one flies
//! the map to it, shows its level, and draws Directions on the decks from where you stand, with the
//! distance and the minutes (`humanity_ship::route`: through the ship's doors, along its streets,
//! round its walls and furniture, by lift and by stairs from one level to another, each ride with its
//! time). The part of the way on the level shown is drawn full, the rest faint. Where no way reaches
//! it yet (the hangars) it says so instead of drawing one.
//!
//! The website mirrors it in the ship plan's dialog (web/shared/ship-find.js), from the same lists
//! and ways written into data/maps/ship_find.json.

use egui::{Pos2, Rect, RichText, Shape, Stroke, Vec2};
use glam::{DVec3, Vec3};
use humanity_core::i18n::{t, tf};
use humanity_ship::finds::{self, Find, FindInputs, MOST_RESULTS};
use humanity_ship::levels::ShipLevel;
use humanity_ship::route::{By, Goal, Leg, Ways};
use humanity_ship::ship_structure::ShipStructure;

use crate::gui::state_types::{FindAboard, Guide, GuideTo, MapDirections, MapsState};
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
/// How far over a floor its level is looked up, metres: over the hair a floor's height rounds by.
const ON_FLOOR_M: f32 = 0.1;
/// How far above its floor the route is drawn, metres: over the rooms' fills.
const ROUTE_LIFT_M: f64 = 0.06;

/// Whether Find shows: aboard, in the System view, at true scale.
pub(super) fn shown(maps: &MapsState) -> bool {
    maps.me.as_ref().is_some_and(|m| m.aboard) && maps.view == MapView::System && !maps.diagram
}

/// Whether the panel says what the game guides you to: when it is not the find on the card, which says
/// so on its own button.
fn guide_shows(state: &GuiState) -> bool {
    state.world.guide.as_ref().is_some_and(|g| !state.tools.maps.find.chosen.as_ref().is_some_and(|f| g.is_find(f)))
}

/// The panel's rows: the box, then the results, or the find chosen and its Directions, and what the
/// game guides you to.
fn rows(state: &GuiState) -> f32 {
    let f = &state.tools.maps.find;
    1.0 + if guide_shows(state) { 1.2 } else { 0.0 } + match (&f.chosen, &f.directions) {
        (Some(_), Some(MapDirections::Walk { legs, .. })) => 3.0 + legs.len() as f32 * 0.8,
        (Some(_), Some(MapDirections::Not(_))) => 5.0,
        (Some(_), None) => 2.0,
        (None, _) if f.query.trim().is_empty() => 0.0,
        (None, _) => f.results.len().max(1) as f32,
    }
}

/// The panel's rectangle this frame, when it shows (the names keep off it).
pub(super) fn panel_rect(theme: &Theme, state: &GuiState, canvas: Rect) -> Option<Rect> {
    let w = PANEL_W.min(canvas.width() * 0.35 - 16.0).max(180.0);
    shown(&state.tools.maps).then(|| Rect::from_min_size(canvas.min + Vec2::new(8.0, PANEL_TOP), Vec2::new(w, rows(state) * ROW_H + theme.spacing_sm * 2.0)))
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

/// A way's metres on foot and its time, rounded up to the minute, saying so when some of it is by
/// lift.
pub fn walk_words(length_m: f32, time_s: f32, rides: bool) -> String {
    let distance = distance_words(length_m);
    let minutes = (time_s / 60.0).ceil() as i64;
    match (minutes <= 1, rides) {
        (true, false) => tf("maps.find.walk_short", &[("distance", &distance)]),
        (false, false) => tf("maps.find.walk", &[("distance", &distance), ("minutes", &minutes)]),
        (true, true) => tf("maps.find.walk_lift_short", &[("distance", &distance)]),
        (false, true) => tf("maps.find.walk_lift", &[("distance", &distance), ("minutes", &minutes)]),
    }
}

/// What a person reads for one leg: "Main Street, 285 m"; a floor over a place's own first one by its
/// level too ("Your home, Storey 2, 6 m"); "Lift down to Your home pod, 18 s"; "Stairs up to Storey 2,
/// 6 m". A ride or a climb inside one place names the level it ends on, one into another place that
/// place. `from` is the place the leg starts in. The website's twin: ship-find.js `legWords`.
pub fn leg_words(ship: &ShipStructure, ways: &Ways, levels: &[ShipLevel], leg: &Leg, from: usize) -> String {
    let place = &ways.places[leg.place];
    let words = finds::place_words(ship, &place.id);
    let level = finds::level_words(levels, place.floors[leg.floor].y);
    let to = if leg.place == from { level.clone() } else { words.clone() };
    let distance = distance_words(leg.length_m);
    let seconds = leg.time_s.ceil() as i64;
    match (leg.by, leg.up) {
        (By::Lift, true) => tf("maps.find.lift_up", &[("place", &to), ("seconds", &seconds)]),
        (By::Lift, false) => tf("maps.find.lift_down", &[("place", &to), ("seconds", &seconds)]),
        (By::Stairs, true) => tf("maps.find.stairs_up", &[("place", &to), ("distance", &distance)]),
        (By::Stairs, false) => tf("maps.find.stairs_down", &[("place", &to), ("distance", &distance)]),
        (By::Ladder, true) => tf("maps.find.ladder_up", &[("place", &to), ("distance", &distance)]),
        (By::Ladder, false) => tf("maps.find.ladder_down", &[("place", &to), ("distance", &distance)]),
        (By::Across | By::Door, _) => {
            let on = if leg.floor == 0 { words } else { tf("maps.find.on_level", &[("place", &words), ("level", &level)]) };
            tf("maps.find.leg", &[("place", &on), ("distance", &distance)])
        }
    }
}

/// THE WAY from `from` (where you stand, ship metres, on your floor) to `find`, over `ways`, the
/// ship's (kept while it stands: `refresh_ways`). The ways are left as they were found, but for the
/// navigation meshes the walk built, which are the ship's.
pub fn directions(ship: &ShipStructure, ways: &mut Ways, from: Vec3, find: &Find) -> MapDirections {
    match find.goal.clone() {
        Some((place, at)) => way_to(ship, ways, from, Some(place), at, find.whole_place),
        None => MapDirections::Not("maps.find.below"),
    }
}

/// The way from `from` to the point `at` in `place` (as `door_points` names it; None for the one `at`
/// stands in), or to anywhere in that place with `whole_place`: Directions and Guide me both ask here.
pub(crate) fn way_to(ship: &ShipStructure, ways: &mut Ways, from: Vec3, place: Option<String>, at: Vec3, whole_place: bool) -> MapDirections {
    let Some(here) = ways.place_near(from, NEAR_M) else { return MapDirections::Not("maps.find.not_on_deck") };
    let there = match &place {
        Some(id) => ways.place_index(id),
        None => ways.place_near(at, NEAR_M),
    };
    let Some(there) = there else { return MapDirections::Not("maps.find.no_way") };
    if whole_place && there == here {
        return MapDirections::Not("maps.find.arrived");
    }
    let mark = ways.mark();
    let goal = if whole_place { Goal::Place(there) } else { Goal::Node(ways.add_point(there, at)) };
    let you = ways.add_point(here, from);
    let route = ways.route(you, goal);
    ways.rewind(mark);
    match route {
        Some(r) if r.length_m < ARRIVED_M && !r.rides() => MapDirections::Not("maps.find.arrived"),
        Some(r) => {
            let levels = humanity_ship::levels::ship_levels(ship);
            let level = |p: &Vec3| humanity_ship::levels::level_at(&levels, p.y + ON_FLOOR_M).map_or(0, |i| levels[i].ordinal);
            let mut at = here;
            let legs = r
                .legs
                .iter()
                .map(|l| {
                    let words = leg_words(ship, ways, &levels, l, at);
                    at = l.place;
                    words
                })
                .collect();
            MapDirections::Walk { legs, next: humanity_ship::route::next_leg(&r.legs), rides: r.rides(), line: r.line.iter().map(|p| (*p, level(p))).collect(), length_m: r.length_m, time_s: r.time_s }
        }
        None => MapDirections::Not("maps.find.no_way"),
    }
}

/// The ship as it stands and every machine in it: your household's as you have arranged it, with the
/// ship's merged in, or the ship's alone when you have none loaded.
fn aboard(state: &GuiState, ship: &ShipStructure) -> FindAboard {
    let (things, footprints) = match state.homes.home_machines.as_ref() {
        Some(home) => finds::things_of(home, ship),
        None => finds::ship_things(&humanity_core::storage::data_dir(), ship),
    };
    FindAboard { ship_rev: state.build.ship_rev, things, footprints }
}

/// What can be found aboard, made for the ship and the machines as they stand (and kept while they
/// do, with reuse on: `FindAboard` says when any of it changed).
fn refresh_list(state: &mut GuiState) {
    let Some(ship) = state.build.ship_structure.as_ref() else {
        state.tools.maps.find.list.clear();
        return;
    };
    let now = aboard(state, ship);
    let find = &mut state.tools.maps.find;
    if humanity_core::reuse::enabled() && find.list_of.as_ref() == Some(&now) {
        return;
    }
    let hangars = finds::hangars(&humanity_core::storage::data_dir()).unwrap_or_else(|e| {
        log::warn!("Find aboard: no hangars ({e})");
        Vec::new()
    });
    find.list = finds::finds(&FindInputs { ship, rooms: &state.world.room_bounds, things: &now.things, hangars: &hangars });
    find.list_of = Some(now);
}

/// The ship's ways (`humanity_ship::route`), for the ship and the machines as they stand: kept while
/// they do, with the navigation meshes the walks so far have built, unless the Dev page's "turn off
/// all reuse" is on, when they are built again for every request (the reuse rule).
pub(crate) fn refresh_ways(state: &mut GuiState) {
    let Some(ship) = state.build.ship_structure.as_ref() else {
        state.tools.maps.find.ways = None;
        return;
    };
    let now = aboard(state, ship);
    let find = &mut state.tools.maps.find;
    if humanity_core::reuse::enabled() && find.ways.is_some() && find.ways_of.as_ref() == Some(&now) {
        return;
    }
    find.ways = Some(Ways::build(ship, &now.footprints, &[]).0);
    find.ways_of = Some(now);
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
    let Some(rect) = panel_rect(theme, state, canvas) else { return };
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
    if guide_shows(state) {
        crate::gui::talk::card::draw_guide(&mut child, theme, state);
    }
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
        MapDirections::Walk { length_m, time_s, rides, legs, .. } => {
            ui.label(RichText::new(walk_words(*length_m, *time_s, *rides)).color(theme.text_primary()));
            for leg in legs {
                ui.label(RichText::new(leg).size(theme.font_size_small).color(theme.text_secondary()));
            }
        }
        MapDirections::Not(key) => {
            ui.add(egui::Label::new(RichText::new(t(key)).size(theme.font_size_small).color(theme.text_secondary())).wrap());
        }
    }
    ui.horizontal(|ui| {
        if state.world.guide.as_ref().is_some_and(|g| g.is_find(find)) {
            if widgets::Button::secondary(t("talk.guide_clear")).hint("talk.guide_clear_hint").show(ui, theme) {
                state.world.guide = None;
            }
        } else if matches!(dirs, MapDirections::Walk { .. }) && widgets::Button::primary(t("maps.find.guide")).hint("maps.find.guide_hint").show(ui, theme) {
            guide_me(state, find);
        }
        if widgets::Button::secondary(t("maps.find.clear")).hint("maps.find.clear_hint").show(ui, theme) {
            clear(&mut state.tools.maps);
        }
    });
}

/// GUIDE ME: into the world, led to `find` (engine/guide.rs), in place of whatever led you before.
pub(crate) fn guide_me(state: &mut GuiState, find: &Find) {
    state.world.guide = Some(Guide::to(GuideTo::Find(find.clone()), find.name.clone()));
    state.enter_world();
}

/// THE ROUTE on the decks, from where you stood to the find, and a pin where the find is. The part of
/// it on the level shown is drawn full and the rest faint and thin, so a way that goes down in a lift
/// reads as going on below; with the whole ship shown it is all full.
pub(super) fn draw_route(paint: &egui::Painter, theme: &Theme, proj: &MapProjector, maps: &MapsState) {
    let (Some(me), Some(find)) = (maps.me.as_ref().filter(|_| shown(maps)), maps.find.chosen.as_ref()) else { return };
    let on_screen = |p: Vec3, lift: f64| proj.project(me.ship_to_world(DVec3::new(p.x as f64, p.y as f64 + lift, p.z as f64))).map(|(q, _)| q);
    if let Some(MapDirections::Walk { line, .. }) = &maps.find.directions {
        let shown = super::ship_view::shown_level(maps);
        for (full, run) in route_runs(line, shown) {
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
        super::labels::paint_with_halo(paint, theme, at + Vec2::new(12.0, -8.0), find.name.clone(), theme.map_label_size, theme.map_label());
    }
}

/// A route's line in runs, each with whether it is on the level `shown` (a stretch is when both its
/// ends are; with no level shown, the whole ship, every stretch is). Consecutive runs share the point
/// they meet at, so the line has no gap. The website's twin: ship-find.js `runs`.
fn route_runs(line: &[(Vec3, i32)], shown: Option<i32>) -> Vec<(bool, Vec<Vec3>)> {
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

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
