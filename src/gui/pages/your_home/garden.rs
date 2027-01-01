//! Your home's crops widget (the dashboard, rungs D3 and D4, 2026-12-18; docs/design/companion-play.md,
//! "The dashboard"): every grow machine of the home as a card with a tile for each of its places,
//! the cards grouped by machine type.
//!
//! WHY. The operator, 2026-12-18: "each tower could be a widget with tower specs and 10 tiles
//! representing the 10 slots on that line. A 2D hydro wall with 10 by 10 a set of tiles for
//! columns/rows of the garden. Each tile could have data next to it about the thing it represents."
//! His page was one line per planter, raw ids for names and a text sort; here each machine is a card
//! with its name, its figures and its places as tiles, in the order a person counts them.
//!
//! WHAT IT DRAWS, from the view (`GrowArea`, built by engine/home_view.rs) and its tiles
//! (`home_view::tiles`, in `GuiState.homes.home_tiles`):
//! - a group per kind of grow machine, A to Z by name (a machine type, or a tower design for crops
//!   tagged with one), then the crops planted by hand; each group's heading says how many machines
//!   and places it has, with a bar of its places' states (ripe, growing, dead, empty) and words for
//!   each;
//! - a card per machine, named by its kind and its number within the kind, counted in natural
//!   order ("Aeroponic tower 3"), with its plant, its figures and a tile for each place: the
//!   machine's real number of places (the farm's, `GrowArea::places`), as many across as its grow
//!   medium stands them (`GrowMedium::place_columns`: a tower's 10 to a ring, a rack's shelves one
//!   above another), each tile the plant's picture (data/garden/plant_icons.json), filled from the
//!   bottom as far as it has grown, its edge in its state's colour. A tile's card on hover, or under
//!   the strip once clicked, says the place's data in words;
//! - one line for crops in machines the home no longer has (a save's older home), never their ids.
//!
//! Lists are data (CLAUDE.md, infinite-of-x): the kinds, their names, their places and how they
//! stand come from the household's files, the grow media and the plants' pictures file; the code
//! holds only how a kind of thing is drawn.

use std::collections::HashMap;

use egui::{RichText, Ui};
use serde::Deserialize;

use humanity_core::i18n::{t, tf, tn};
use humanity_systems::home_view::tiles::{AreaTiles, Cell};
use humanity_systems::home_view::{GrowArea, HomeView};

use super::layout::Layout;
use super::{colour, Domain};
use crate::gui::kept_json::KeptJson;
use crate::gui::theme::Theme;
use crate::gui::widgets::stacked_bar::{self, Part};
use crate::gui::widgets::tile_grid::{self, Tile};
use crate::gui::widgets::{self, cards};
use crate::gui::GuiState;

/// The plants' pictures (data/garden/plant_icons.json).
#[derive(Debug, Default, Deserialize)]
struct PlantIcons {
    #[serde(default)]
    fallback: String,
    #[serde(default)]
    dead: String,
    #[serde(default)]
    plants: HashMap<String, String>,
}

// reuse: site: kept only while the file's modified time matches (gui/kept_json.rs); with all reuse
// off, read every frame.
static ICONS: KeptJson<PlantIcons> = KeptJson::new("garden/plant_icons.json");

/// What sort of grow area an area is, for its group.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum Kind {
    /// A grow machine of the home, by its type ("aeroponic_tower_nutrition").
    Machine(String),
    /// Crops tagged with a tower design's id ("nutrition") in a world whose machines the farm has
    /// not published yet: the tower that design names.
    Design(String),
    /// Crops planted by hand in no machine.
    ByHand,
    /// Crops tagged with a machine the home does not have: a save's older home.
    Older,
}

impl Kind {
    /// Its key, for the page's jump to its group and the tiles' state.
    pub(super) fn key(&self) -> String {
        match self {
            Kind::Machine(m) => format!("m:{m}"),
            Kind::Design(d) => format!("d:{d}"),
            Kind::ByHand => "hand".into(),
            Kind::Older => "older".into(),
        }
    }
}

/// The kind of grow area `a`.
pub(super) fn kind_of(state: &GuiState, a: &GrowArea) -> Kind {
    if !a.machine.is_empty() {
        Kind::Machine(a.machine.clone())
    } else if a.area.is_empty() {
        Kind::ByHand
    } else if state.build.tower_configs.iter().any(|tc| tc.id == a.area) {
        Kind::Design(a.area.clone())
    } else if let Some(machine) = state.homes.home_machines.as_ref().and_then(|h| h.kind_of(&a.area)) {
        // The farm has said nothing yet (the world was not entered), so the home's own list says what stands there: a new
        // home's 272 plants were "crops from an older home" until you went in (2027-01-01).
        Kind::Machine(machine.to_string())
    } else {
        Kind::Older
    }
}

/// A kind's name: the household's name for the machine type (its garden area's label, else the
/// catalog's), a tower design's name, or words for the two others.
pub(super) fn kind_title(state: &GuiState, kind: &Kind) -> String {
    match kind {
        Kind::Machine(m) => state.homes.garden_areas.iter().find(|g| &g.machine_id == m).map(|g| g.label.clone()).unwrap_or_else(|| super::machine_name(state, m)),
        Kind::Design(d) => state.build.tower_configs.iter().find(|tc| &tc.id == d).map(|tc| tc.name.clone()).unwrap_or_else(|| super::readable(d)),
        Kind::ByHand => t("your_home.by_hand").to_string(),
        Kind::Older => t("your_home.older_title").to_string(),
    }
}

/// One group: its kind, its name and its areas in the view's order (natural).
pub(super) struct Group<'v> {
    pub kind: Kind,
    pub title: String,
    pub areas: Vec<&'v GrowArea>,
}

/// The view's grow areas in their groups: the machine kinds A to Z by name, then the crops planted
/// by hand, then those from an older home.
pub(super) fn groups<'v>(state: &GuiState, view: &'v HomeView) -> Vec<Group<'v>> {
    let mut out: Vec<Group> = Vec::new();
    for a in &view.crops {
        let kind = kind_of(state, a);
        match out.iter_mut().find(|g| g.kind == kind) {
            Some(g) => g.areas.push(a),
            None => {
                let title = kind_title(state, &kind);
                out.push(Group { kind, title, areas: vec![a] });
            }
        }
    }
    let rank = |k: &Kind| match k {
        Kind::Machine(_) | Kind::Design(_) => 0,
        Kind::ByHand => 1,
        Kind::Older => 2,
    };
    out.sort_by(|x, y| rank(&x.kind).cmp(&rank(&y.kind)).then_with(|| x.title.to_lowercase().cmp(&y.title.to_lowercase())));
    out
}

/// Each grow area's name as the page says it: its kind's name with its number within the kind
/// ("Aeroponic tower 3"; the name alone for a kind with one), "Planted by hand", or the older
/// home's words.
pub(super) fn titles(state: &GuiState, view: &HomeView) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for g in groups(state, view) {
        let one = g.areas.len() == 1;
        for (i, a) in g.areas.iter().enumerate() {
            let title = match g.kind {
                Kind::ByHand | Kind::Older => g.title.clone(),
                _ if one => g.title.clone(),
                _ => tf("your_home.numbered", &[("name", &g.title), ("n", &(i + 1))]),
            };
            out.insert(a.area.clone(), title);
        }
    }
    out
}

/// How many places area `a` has: the farm's number, else its tower design's cups or its grow
/// medium's plots, never fewer than its highest planted place (a save that planted more).
fn places_of(state: &GuiState, a: &GrowArea, kind: &Kind, tiles: Option<&AreaTiles>) -> u32 {
    let planted = tiles.map_or(0, |t| t.cells.iter().map(|c| c.slot + 1).max().unwrap_or(0));
    let known = if a.places > 0 {
        a.places
    } else {
        match kind {
            Kind::Design(d) => state.build.tower_configs.iter().find(|tc| &tc.id == d).map_or(0, |tc| tc.slots),
            Kind::Machine(m) => medium(state, m).map_or(0, |md| md.plots.max(1)),
            _ => 0,
        }
    };
    known.max(planted)
}

/// The grow medium a machine type grows in (data/garden/grow_media.ron).
fn medium<'s>(state: &'s GuiState, machine: &str) -> Option<&'s humanity_systems::grow_machines::GrowMedium> {
    state.homes.grow_media.iter().find(|m| m.matches(machine))
}

/// How many of a kind's places stand across: its medium's `place_columns`, or as many as fit.
fn columns_of(state: &GuiState, kind: &Kind) -> Option<u32> {
    let machine = match kind {
        Kind::Machine(m) => m.clone(),
        Kind::Design(d) => format!("aeroponic_tower_{d}"),
        _ => return None,
    };
    medium(state, &machine).map(|m| m.place_columns).filter(|c| *c > 0)
}

/// What one place of area `a` is called, with a count: "50 cups", "2 plots", "5 shelves".
fn unit_count(unit: &str, n: u32) -> String {
    let key = match unit {
        "cup" => "your_home.unit_cups",
        "plot" => "your_home.unit_plots",
        "shelf" => "your_home.unit_shelves",
        _ => "your_home.unit_places",
    };
    tn(key, i64::from(n), &[])
}

/// One place by its number (1-based): "Cup 12", "Plot 2", "Shelf 3".
fn unit_named(unit: &str, n: u32) -> String {
    let key = match unit {
        "cup" => "your_home.unit_cup_n",
        "plot" => "your_home.unit_plot_n",
        "shelf" => "your_home.unit_shelf_n",
        _ => "your_home.unit_place_n",
    };
    tf(key, &[("n", &n)])
}

/// The unit a kind's places go by when the view does not say (a tower design's cups).
fn unit_of(a: &GrowArea, kind: &Kind) -> String {
    if !a.unit.is_empty() {
        a.unit.clone()
    } else if matches!(kind, Kind::Design(_)) || a.machine.starts_with("aeroponic_tower") {
        "cup".into()
    } else {
        String::new()
    }
}

/// The crops widget's body (its heading is the page's).
pub(super) fn draw(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, layout: &Layout) {
    if view.crops.is_empty() {
        super::line(ui, theme, t("your_home.crops_none_detail"), theme.text_secondary());
        super::hands(ui, theme, "your_home.hands_crops");
        return;
    }
    // With the file unreadable (the log says why) the tiles show no pictures, their states still drawn.
    let kept = ICONS.get();
    let none = PlantIcons::default();
    let icons: &PlantIcons = kept.as_deref().unwrap_or(&none);
    let by_area: HashMap<&str, &AreaTiles> = state.homes.home_tiles.iter().map(|t| (t.area.as_str(), t)).collect();
    let titles = titles(state, view);
    for g in groups(state, view) {
        if g.kind == Kind::Older {
            older_line(ui, theme, &g);
            continue;
        }
        group(ui, theme, state, view, layout, &g, &by_area, &titles, icons);
    }
    super::hands(ui, theme, "your_home.hands_crops");
}

/// The crops from an older home, one line, never their ids (the operator's page showed 58 such
/// tags as raw ids: `ntower_0` to `ntower_23`, `mush_0` and the rest).
fn older_line(ui: &mut Ui, theme: &Theme, g: &Group) {
    let crops: u32 = g.areas.iter().map(|a| a.crops + a.dead).sum();
    let rect = ui
        .vertical(|ui| {
            ui.add_space(theme.spacing_sm);
            ui.add(egui::Label::new(RichText::new(&g.title).size(theme.font_size_body).strong().color(theme.text_primary())).wrap());
            super::line(ui, theme, &tn("your_home.older_line", i64::from(crops), &[]), theme.warning());
        })
        .response
        .rect;
    super::mark_target(ui, theme, &format!("crops:{}", g.kind.key()), rect);
}

/// One group: its heading, its bar of places, and a card per machine.
#[allow(clippy::too_many_arguments)]
fn group(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, layout: &Layout, g: &Group, by_area: &HashMap<&str, &AreaTiles>, titles: &HashMap<String, String>, icons: &PlantIcons) {
    let columns = columns_of(state, &g.kind);
    let size = tile_grid::tile_size(ui, layout.tile_size);
    let gap = (theme.spacing_xs * 0.75).max(2.0);
    // A card as wide as its places stand across (a tower's ring of 10), at least most of a widget.
    let across = columns.unwrap_or(10).max(1) as f32;
    let strip = across * size + (across - 1.0) * gap;
    let card_w = strip.max(layout.card_width * 0.6);
    let rect = ui
        .vertical(|ui| {
            ui.add_space(theme.spacing_sm);
            let (mut ripe, mut growing, mut dead, mut places, mut planted) = (0u32, 0u32, 0u32, 0u32, 0u32);
            for a in &g.areas {
                let tiles = by_area.get(a.area.as_str()).copied();
                ripe += a.ripe;
                growing += a.crops.saturating_sub(a.ripe);
                dead += a.dead;
                planted += a.crops + a.dead;
                places += places_of(state, a, &g.kind, tiles);
            }
            let unit = g.areas.first().map(|a| unit_of(a, &g.kind)).unwrap_or_default();
            let heading = if g.kind == Kind::ByHand { g.title.clone() } else { tn("your_home.counted", g.areas.len() as i64, &[("machine", &g.title)]) };
            ui.add(egui::Label::new(RichText::new(heading).size(theme.font_size_heading).strong().color(theme.text_primary())).wrap());
            if places > 0 {
                super::line(ui, theme, &tf("your_home.area_spec", &[("places", &unit_count(&unit, places)), ("planted", &planted)]), theme.text_secondary());
            }
            let empty = places.saturating_sub(planted);
            let parts = vec![
                Part { name: t("your_home.part_ripe").to_string(), value: f64::from(ripe), words: tn("your_home.crops_ripe", i64::from(ripe), &[]), colour: theme.success() },
                Part { name: t("your_home.part_growing").to_string(), value: f64::from(growing), words: tn("your_home.crops_growing", i64::from(growing), &[]), colour: theme.info() },
                Part { name: t("your_home.part_dead").to_string(), value: f64::from(dead), words: tn("your_home.crops_dead", i64::from(dead), &[]), colour: theme.danger() },
                Part { name: t("your_home.part_empty").to_string(), value: f64::from(empty), words: tn("your_home.places_empty", i64::from(empty), &[]), colour: theme.slider_track() },
            ];
            stacked_bar::show(ui, theme, &parts, theme.spacing_sm.max(8.0));
            ui.add_space(theme.spacing_xs);
            cards::Grid::new(("your_home_areas", g.kind.key())).min_width(card_w).top_aligned().keep_column_width().show(ui, theme, g.areas.len(), |ui, i| {
                let a = g.areas[i];
                let title = titles.get(&a.area).cloned().unwrap_or_default();
                area_card(ui, theme, state, view, a, &title, &g.kind, by_area.get(a.area.as_str()).copied(), columns, layout.tile_size, icons);
            });
        })
        .response
        .rect;
    super::mark_target(ui, theme, &format!("crops:{}", g.kind.key()), rect);
}

/// One grow machine's card: its name, its plant, its figures, a tile for each place, and the
/// chosen place's data.
#[allow(clippy::too_many_arguments)]
fn area_card(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, a: &GrowArea, title: &str, kind: &Kind, tiles: Option<&AreaTiles>, columns: Option<u32>, size: f32, icons: &PlantIcons) {
    let places = places_of(state, a, kind, tiles);
    let unit = unit_of(a, kind);
    ui.add(egui::Label::new(RichText::new(title).size(theme.font_size_body).strong().color(theme.text_primary())).wrap());
    if a.crops > 0 {
        let name = view.plant_names.get(&a.plant).cloned().unwrap_or_else(|| a.plant.clone());
        let mut grows = format!("{} {name}", icon_of(icons, &a.plant));
        if a.others > 0 {
            grows = format!("{grows} {}", tn("your_home.area_others", i64::from(a.others), &[]));
        }
        ui.add(widgets::emoji::Label::new(RichText::new(grows).size(theme.font_size_body).color(theme.text_primary())).wrap());
    }
    if places > 0 {
        let planted = a.crops + a.dead;
        super::line(ui, theme, &tf("your_home.area_spec", &[("places", &unit_count(&unit, places)), ("planted", &planted)]), theme.text_secondary());
    }
    // The tiles: every place, planted or empty.
    let cells: HashMap<u32, &Cell> = tiles.map(|t| t.cells.iter().map(|c| (c.slot, c)).collect()).unwrap_or_default();
    let count = places.max(cells.keys().map(|s| s + 1).max().unwrap_or(0));
    if count > 0 {
        let list: Vec<Tile> = (0..count).map(|slot| tile_of(theme, cells.get(&slot).copied(), slot, &unit, view, icons)).collect();
        let sel_id = ui.make_persistent_id(("your_home_place", &a.area));
        let selected = ui.data(|m| m.get_temp::<usize>(sel_id));
        let clicked = tile_grid::show(ui, theme, ("your_home_area", &a.area), &list, size, columns, selected, |ui, i| {
            for (k, words) in place_words(cells.get(&(i as u32)).copied(), i as u32, &unit, view).into_iter().enumerate() {
                let c = if k == 0 { theme.text_primary() } else { theme.text_secondary() };
                ui.label(RichText::new(words).size(theme.font_size_body).color(c));
            }
        });
        if let Some(i) = clicked {
            let next = if selected == Some(i) { None } else { Some(i) };
            ui.data_mut(|m| match next {
                Some(i) => {
                    m.insert_temp(sel_id, i);
                }
                None => {
                    m.remove::<usize>(sel_id);
                }
            });
        }
        if let Some(i) = ui.data(|m| m.get_temp::<usize>(sel_id)).filter(|i| *i < list.len()) {
            ui.add_space(theme.spacing_xs);
            let words = place_words(cells.get(&(i as u32)).copied(), i as u32, &unit, view).join(". ");
            super::line(ui, theme, &words, theme.text_primary());
        }
    }
    for (words, s) in super::area_lines(a, view).into_iter().skip(usize::from(a.crops > 0)) {
        super::line(ui, theme, &words, s.map_or(theme.text_secondary(), |s| colour(theme, s)));
    }
}

/// A plant's picture: its own from the file, else the file's fallback.
fn icon_of<'i>(icons: &'i PlantIcons, plant: &str) -> &'i str {
    icons.plants.get(plant).map(String::as_str).unwrap_or(icons.fallback.as_str())
}

/// One place as a tile.
fn tile_of<'i>(theme: &Theme, cell: Option<&Cell>, slot: u32, unit: &str, view: &HomeView, icons: &'i PlantIcons) -> Tile<'i> {
    let Some(c) = cell else {
        return Tile { icon: "", fill: 0.0, fill_colour: theme.bg_tertiary(), edge: theme.border(), empty: true, name: tf("your_home.place_empty", &[("place", &unit_named(unit, slot + 1))]) };
    };
    let (fill, fill_colour, edge) = if c.dead {
        (1.0, theme.danger().gamma_multiply(0.25), theme.danger())
    } else if c.ripe {
        (1.0, theme.success().gamma_multiply(0.45), theme.success())
    } else {
        let edge = if c.thirsty { theme.warning() } else { theme.border() };
        (f32::from(c.growth) / 100.0, theme.info().gamma_multiply(0.35), edge)
    };
    let icon = if c.dead && !icons.dead.is_empty() { icons.dead.as_str() } else { icon_of(icons, &c.plant) };
    Tile { icon, fill, fill_colour, edge, empty: false, name: place_words(Some(c), slot, unit, view).join(". ") }
}

/// A place's data in words: its name and plant, how it stands, its health and water.
pub(super) fn place_words(cell: Option<&Cell>, slot: u32, unit: &str, view: &HomeView) -> Vec<String> {
    let place = unit_named(unit, slot + 1);
    let Some(c) = cell else {
        return vec![tf("your_home.place_empty", &[("place", &place)])];
    };
    let plant = view.plant_names.get(&c.plant).cloned().unwrap_or_else(|| c.plant.clone());
    let mut out = vec![tf("your_home.place_title", &[("place", &place), ("plant", &plant)])];
    if c.dead {
        out.push(t("your_home.place_dead").to_string());
        return out;
    }
    if c.ripe {
        out.push(t("your_home.place_ripe").to_string());
    } else if let Some(at) = c.ripe_at {
        out.push(tf("your_home.place_growing", &[("pct", &c.growth), ("when", &super::when(at, view))]));
    }
    if c.thirsty {
        out.push(t("your_home.place_thirsty").to_string());
    }
    out.push(tf("your_home.area_health", &[("health", &c.health), ("water", &c.water)]));
    out
}

/// How the crops stand on the status band: the living crops the home can reach as the headline.
pub(super) fn headline(state: &GuiState, view: &HomeView) -> String {
    let living: u32 = view.crops.iter().filter(|a| !is_older_area(state, a)).map(|a| a.crops).sum();
    tn("your_home.stat_plants", i64::from(living), &[])
}

/// The jump key of the group an area is in, for a need's line.
pub(super) fn group_key(state: &GuiState, view: &HomeView, area: &str) -> String {
    view.crops.iter().find(|a| a.area == area).map(|a| format!("crops:{}", kind_of(state, a).key())).unwrap_or_else(|| Domain::Crops.id().to_string())
}

/// Whether area `area` is in a machine the home no longer has (its hand jobs cannot be done).
pub(super) fn is_older(state: &GuiState, view: &HomeView, area: &str) -> bool {
    view.crops.iter().find(|a| a.area == area).is_some_and(|a| is_older_area(state, a))
}

/// Whether grow area `a` is in a machine the home no longer has.
pub(super) fn is_older_area(state: &GuiState, a: &GrowArea) -> bool {
    kind_of(state, a) == Kind::Older
}
