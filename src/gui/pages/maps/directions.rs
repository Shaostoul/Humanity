//! DIRECTIONS ABOARD (Maps increment 4; docs/design/maps-zoom-to-anything.md, "Increment 4: finding your
//! way aboard"): the way to a find over the ship's ways (`humanity_ship::route`) and the words a person
//! reads for it; its line on the decks is route_line.rs. The Map's Find panel (search.rs) and Guide me
//! (engine/guide.rs) both ask here.

use glam::Vec3;
use humanity_core::i18n::tf;
use humanity_ship::finds::{self, Find};
use humanity_ship::levels::ShipLevel;
use humanity_ship::route::{By, Goal, Leg, Rides, Ways};
use humanity_ship::ship_structure::ShipStructure;

use crate::gui::state_types::{InTram, MapDirections};
use crate::gui::GuiState;

use super::search::aboard;

/// Standing in no place's box (a doorway), you are at the nearest place this near, metres.
const NEAR_M: f32 = 2.0;
/// A walk to a point shorter than this, metres, is no walk: you are there. In a whole place you are there
/// when you stand in it, and not in the street before its open side.
const ARRIVED_M: f32 = 2.0;
/// What a way answers when you are there.
pub(crate) const ARRIVED: &str = "maps.find.arrived";
/// How far over a floor its level is looked up, metres: over the hair a floor's height rounds by.
pub(super) const ON_FLOOR_M: f32 = 0.1;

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

/// A way's metres on foot and its time, rounded up to the minute, naming what it rides and nothing it
/// does not: a lift, a tram or both (`Route::rides`).
pub fn walk_words(length_m: f32, time_s: f32, rides: Rides) -> String {
    let distance = distance_words(length_m);
    let minutes = (time_s / 60.0).ceil() as i64;
    if rides.tram {
        let key = if rides.lift { "maps.find.walk_tram" } else { "maps.find.walk_tram_only" };
        return tf(key, &[("distance", &distance), ("minutes", &minutes)]);
    }
    match (minutes <= 1, rides.lift) {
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
        if !matches!(out, MapDirections::Walk { rides: Rides { tram: true, .. }, .. }) {
            return out;
        }
    }
    match way_to(ship, ways, tram.next, place, at, whole_place) {
        MapDirections::Walk { line, length_m, time_s, mut legs, rides, .. } => {
            let stop = ways.place_at(tram.next).map(|i| finds::place_words(ship, &ways.places[i].id)).unwrap_or_default();
            legs.insert(0, tf("maps.find.tram_on", &[("place", &stop), ("minutes", &tram.minutes)]));
            MapDirections::Walk { line, length_m, time_s: time_s + tram.minutes as f32 * 60.0, rides: Rides { tram: true, ..rides }, legs, next: Some(0) }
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
        Some(r) if !whole_place && r.length_m < ARRIVED_M && r.rides().none() => MapDirections::Not(ARRIVED),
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
