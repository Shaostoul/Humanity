//! DIRECTIONS ABOARD (Maps increment 4; docs/design/maps-zoom-to-anything.md, "Increment 4: finding your
//! way aboard"): the way to a find over the ship's ways (`humanity_ship::route`), the words a person
//! reads for it, and its line on the decks. The Map's Find panel (search.rs) and Guide me
//! (engine/guide.rs) both ask here.

use egui::{Pos2, Shape, Stroke, Vec2};
use glam::{DVec3, Vec3};
use humanity_core::i18n::tf;
use humanity_ship::finds::{self, Find};
use humanity_ship::levels::ShipLevel;
use humanity_ship::route::{By, Goal, Leg, Ways};
use humanity_ship::ship_structure::ShipStructure;

use crate::gui::state_types::{InTram, MapDirections, MapsState};
use crate::gui::theme::Theme;
use crate::gui::GuiState;

use super::camera::MapProjector;
use super::search::{aboard, shown};

/// Standing in no place's box (a doorway), you are at the nearest place this near, metres.
const NEAR_M: f32 = 2.0;
/// A walk shorter than this, metres, is no walk: you are there.
const ARRIVED_M: f32 = 2.0;
/// What a way answers when you are there.
pub(crate) const ARRIVED: &str = "maps.find.arrived";
/// How far over a floor its level is looked up, metres: over the hair a floor's height rounds by.
pub(super) const ON_FLOOR_M: f32 = 0.1;
/// How far above its floor the route is drawn, metres: over the rooms' fills.
const ROUTE_LIFT_M: f64 = 0.06;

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
/// lift or by tram (`rides`, `Route::rides`).
pub fn walk_words(length_m: f32, time_s: f32, rides: Option<By>) -> String {
    let distance = distance_words(length_m);
    let minutes = (time_s / 60.0).ceil() as i64;
    if rides == Some(By::Tram) {
        return tf("maps.find.walk_tram", &[("distance", &distance), ("minutes", &minutes)]);
    }
    match (minutes <= 1, rides.is_some()) {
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
        (By::Tram, _) => tf("maps.find.tram", &[("place", &to), ("minutes", &((leg.time_s / 60.0).ceil() as i64))]),
        (By::Across | By::Door, _) => {
            let on = if leg.floor == 0 { words } else { tf("maps.find.on_level", &[("place", &words), ("level", &level)]) };
            tf("maps.find.leg", &[("place", &on), ("distance", &distance)])
        }
    }
}

/// THE WAY from `from` (where you stand, ship metres, on your floor, or in the tram `tram`) to `find`, over
/// `ways`, the ship's (kept while it stands: `refresh_ways`). The ways are left as they were found, but
/// for the navigation meshes the walk built, which are the ship's.
pub fn directions(ship: &ShipStructure, ways: &mut Ways, from: Vec3, tram: Option<InTram>, find: &Find) -> MapDirections {
    match find.goal.clone() {
        Some((place, at)) => way_from(ship, ways, from, tram, Some(place), at, find.whole_place),
        None => MapDirections::Not("maps.find.below"),
    }
}

/// The way on from where you are, on foot or in a tram, to `at` (`way_to`): Directions and Guide me both
/// ask here. From a tram that stands with its doors open it is the way from that platform, unless that
/// way goes by tram: you are in one. Then, and under way, it is the ride to the next stop and the way on
/// from there.
pub(crate) fn way_from(ship: &ShipStructure, ways: &mut Ways, feet: Vec3, tram: Option<InTram>, place: Option<String>, at: Vec3, whole_place: bool) -> MapDirections {
    let Some(tram) = tram else { return way_to(ship, ways, feet, place, at, whole_place) };
    if let Some(here) = tram.here {
        let out = way_to(ship, ways, here, place.clone(), at, whole_place);
        if !matches!(out, MapDirections::Walk { rides: Some(By::Tram), .. }) {
            return out;
        }
    }
    match way_to(ship, ways, tram.next, place, at, whole_place) {
        MapDirections::Walk { line, length_m, time_s, mut legs, .. } => {
            let stop = ways.place_at(tram.next).map(|i| finds::place_words(ship, &ways.places[i].id)).unwrap_or_default();
            legs.insert(0, tf("maps.find.tram_on", &[("place", &stop), ("minutes", &tram.minutes)]));
            MapDirections::Walk { line, length_m, time_s: time_s + tram.minutes as f32 * 60.0, rides: Some(By::Tram), legs, next: Some(0) }
        }
        MapDirections::Not(ARRIVED) => MapDirections::Not("maps.find.tram_stay"),
        not => not,
    }
}

/// The way from `from` to the point `at` in `place` (as `door_points` names it; None for the one `at`
/// stands in), or to anywhere in that place with `whole_place`.
fn way_to(ship: &ShipStructure, ways: &mut Ways, from: Vec3, place: Option<String>, at: Vec3, whole_place: bool) -> MapDirections {
    let Some(here) = ways.place_near(from, NEAR_M) else { return MapDirections::Not("maps.find.not_on_deck") };
    let there = match &place {
        Some(id) => ways.place_index(id),
        None => ways.place_near(at, NEAR_M),
    };
    let Some(there) = there else { return MapDirections::Not("maps.find.no_way") };
    if whole_place && there == here {
        return MapDirections::Not(ARRIVED);
    }
    let mark = ways.mark();
    let goal = if whole_place { Goal::Place(there) } else { Goal::Node(ways.add_point(there, at)) };
    let you = ways.add_point(here, from);
    let route = ways.route(you, goal);
    ways.rewind(mark);
    match route {
        Some(r) if r.length_m < ARRIVED_M && r.rides().is_none() => MapDirections::Not(ARRIVED),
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
