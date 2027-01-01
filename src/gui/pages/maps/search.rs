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
//! and ways written into data/maps/ship_find.json. The way itself, its words and its line on the decks
//! are in directions.rs.

use egui::{Pos2, Rect, RichText, Vec2};
use glam::{DVec3, Vec3};
use humanity_core::i18n::t;
use humanity_ship::finds::{self, Find, FindInputs, MOST_RESULTS};
use humanity_ship::ship_structure::ShipStructure;

use crate::gui::state_types::{FindAboard, Guide, GuideTo, MapDirections, MapsState};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, floating_card, hint::Hint};
use crate::gui::GuiState;

use super::camera::{MapAnchor, MapScene};
use super::directions::{directions, refresh_ways, walk_words};
use super::ship_view::{INSIDE_PITCH_RAD, INSIDE_VIEW_M};
use super::MapView;

/// The panel's widest and narrowest, its top (under the follow row) and the Find box's height, px.
const PANEL_W: f32 = 300.0;
const PANEL_LEAST_W: f32 = 180.0;
const PANEL_TOP: f32 = 38.0;
const BOX_H: f32 = 20.0;
/// The panel's card (`floating_card::drawn_rect` says where it stands, for the names to keep off it).
pub(super) const CARD: &str = "maps_find";
/// Whether Find shows: aboard, in the System view, at true scale.
pub(super) fn shown(maps: &MapsState) -> bool {
    maps.me.as_ref().is_some_and(|m| m.aboard) && maps.view == MapView::System && !maps.diagram
}

/// Whether the panel says what the game guides you to: when it is not the find on the card, which says
/// so on its own button.
fn guide_shows(state: &GuiState) -> bool {
    state.world.guide.as_ref().is_some_and(|g| !state.tools.maps.find.chosen.as_ref().is_some_and(|f| g.is_find(f)))
}

/// The ship as it stands and every machine in it: your household's as you have arranged it, with the
/// ship's merged in, or the ship's alone when you have none loaded.
pub(super) fn aboard(state: &GuiState, ship: &ShipStructure) -> FindAboard {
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
    find.list = finds::finds(&FindInputs { ship, rooms: &state.world.room_bounds, things: &now.things, hangars: &hangars, cargo_hall: ship.lowest.as_ref().and_then(|l| humanity_ship::ways::cargo::entrance(&humanity_core::storage::data_dir(), l)) });
    find.list_of = Some(now);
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
    let (from, tram) = (your_feet(state), state.world.in_tram);
    let directions = match (state.build.ship_structure.as_ref(), state.tools.maps.find.ways.as_mut(), from) {
        (Some(ship), Some(ways), Some(from)) => directions(ship, ways, from, tram, &find),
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
pub(super) fn draw_panel(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, canvas: Rect, bar: Rect) {
    if !shown(&state.tools.maps) {
        return;
    }
    let (at, width) = place(canvas, bar);
    floating_card::show(ui, theme, CARD, at, width, |ui| draw_find(ui, theme, state));
}

/// Where the panel stands and how wide: beside the layers' buttons (`bar`, where they were drawn) as
/// far as they leave room, under them where that is too narrow to type in (BUG-762).
pub(super) fn place(canvas: Rect, bar: Rect) -> (Pos2, f32) {
    let width = PANEL_W.min(canvas.width() * 0.35 - 16.0).max(PANEL_LEAST_W);
    let beside = bar.left() - canvas.left() - 16.0;
    if beside >= PANEL_LEAST_W {
        (canvas.min + Vec2::new(8.0, PANEL_TOP), width.min(beside))
    } else {
        (Pos2::new(canvas.left() + 8.0, bar.bottom() + 4.0), width)
    }
}

fn draw_find(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let mut typed = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("maps.find.title")).strong().color(theme.text_primary())).hint("maps.find.box_hint");
        let field = ui
            .add_sized([ui.available_width(), BOX_H], egui::TextEdit::singleline(&mut state.tools.maps.find.query).hint_text(t("maps.find.box")))
            .hint("maps.find.box_hint");
        typed = field.changed();
    });
    if guide_shows(state) {
        crate::gui::talk::card::draw_guide(ui, theme, state);
    }
    if typed {
        state.tools.maps.find.chosen = None;
        state.tools.maps.find.directions = None;
        search(state);
    }
    let maps = &state.tools.maps;
    if let (Some(find), Some(dirs)) = (maps.find.chosen.clone(), maps.find.directions.clone()) {
        draw_directions(ui, theme, state, &find, &dirs);
        return;
    }
    if maps.find.query.trim().is_empty() {
        return;
    }
    if maps.find.results.is_empty() {
        ui.label(RichText::new(t("maps.find.none")).size(theme.font_size_small).color(theme.text_muted()));
        return;
    }
    let mut picked = None;
    for f in &maps.find.results {
        let label = format!("{}  \u{00B7}  {}", f.name, f.kind_words());
        if widgets::Button::ghost(&label).full_width().hint("maps.find.result_hint").show(ui, theme) {
            picked = Some(f.clone());
        }
    }
    if let Some(f) = picked {
        choose(state, f);
    }
}

/// The find chosen, its Directions (the walk's length, time and legs, or why there is none) and Clear.
fn draw_directions(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, find: &Find, dirs: &MapDirections) {
    ui.horizontal_wrapped(|ui| {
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
    ui.horizontal_wrapped(|ui| {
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

/// YOUR OWN HOME, as Find names it; None for a guest, whose home stands on no plot of the ship they are on.
pub(crate) fn own_home(state: &mut GuiState) -> Option<Find> {
    let id = format!("home:{}", state.build.ship_structure.as_ref()?.home_plot()?.id);
    refresh_list(state);
    state.tools.maps.find.list.iter().find(|f| f.id == id).cloned()
}

/// GUIDE ME: into the world, led to `find` (engine/guide.rs), in place of whatever led you before.
pub(crate) fn guide_me(state: &mut GuiState, find: &Find) {
    state.world.guide = Some(Guide::to(GuideTo::Find(find.clone()), find.name.clone()));
    state.enter_world();
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
