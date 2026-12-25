//! COLONY (2026-12-20, docs/design/top-menu-and-game-pages.md section 10, the third of Play's four
//! pages): the place your home stands in, and the other colonies there are. The brief: "Word it so
//! it fits any colony, not only a ship", so every word on this page names the colony, never a ship.
//!
//! THE COLONIES ARE DATA (2026-12-21, docs/design/colonies.md; the operator: "let's start with 2
//! colonies. The first one is Earth and the other is the mothership"). Each file in
//! `data/colonies/` is one colony (`Colony`): its name and line by key, its kind (a ship or a
//! planet), whether new homes start there, and a planet colony's planet file. A switch at the top
//! names every colony, yours first and marked, then the rest A to Z; the cards below are the chosen
//! one's. Which widgets fit a colony follows from its kind ([`fits`]): what a widget can draw
//! depends on what it reads (the power card reads the mothership's plant), so that rule is code.
//!
//! WHAT IT HOLDS, as `data/gui/colony.json` lists its widgets (Notepad; read again when saved,
//! `KeptJson`). The page has no Arrange control yet: the file is edited in a text editor, a gap
//! logged in docs/design/in-app-ops.md.
//! - "where": whether your home is in the colony shown and, in a ship colony, where in it, by the
//!   address the Map's Find gives your home (`humanity_ship::finds::address`).
//! - "planet": a planet colony's size, gravity and day, read from the planet file the game draws
//!   it from (`data/planets/earth.ron` for Earth), never copied into the colony's file.
//! - "trading": game items between players (`trading/card.rs`): how a trade works, your trades, an open one and the
//!   sell orders. A page of Play's until 2026-12-24; it fits any colony, since people meet in all of them. A `wide` card.
//! - "market": what things cost there and how much of each is made in a year, in a colony whose file
//!   names a market file (`colony/market.rs`; Earth's is the real world's). A `wide` card.
//! - "power": the colony's power plant and your home's tie to it. The Ship status page showed it
//!   until that page folded into Your home on 2026-12-18. It moved out of Your home to here the
//!   day this page was built. The rows are the plant (data/ship_power.ron), whether your home is on
//!   it, what your home draws and gives back now, and the meter's totals. Your home keeps its own
//!   power, with the one flow chart in which the colony's feed is one of its sources, and the graph
//!   of what it draws and gives back.
//! - "air": the air of the ring your home is on (docs/design/ship-life-support.md section 12.7): one
//!   word and one sentence for how it stands, what comes next if something has failed, the readings,
//!   and who takes carbon dioxide in and who gives it back. The ship's own balance
//!   (`humanity_systems::ship_air`) works it all out; this draws it.
//! - "yard": the ship's yard (`humanity_systems::yard`, docs/design/ore-to-parts.md rung 7): how far the
//!   ship's next ring has come, what the yard brings in and lays an hour, what sets its pace, and what your home
//!   gave it, with a press that sends metal from home storage.
//! - "ways": a button to the Map, whose Find and Directions (Maps increment 4, aboard) find the
//!   colony's places, streets, homes, rooms, lifts and hangars. Nothing of the map is drawn twice.
//! - "captain", "crew", "hangars": the colony's captain, the people who live and work in it, and the
//!   hangars' comings and goings. Spaces today, which say plainly what will be there and that
//!   nothing is yet; the crew and logistics lanes fill them.
//!
//! THE SHIP'S SPEC SHEET opens from the head of a ship colony ("Spec sheet", widgets/spec_sheet.rs,
//! docs/design/spec-sheets.md): a model of the ship to turn, and its numbers.
//!
//! WHAT IT READS: the colonies from `data/colonies/` (`KeptJsonDir`, read again when a file is
//! added, removed or saved); a planet's file (`KeptRon`, the one asked for last) and a market's
//! (`KeptJsonAt`, the same way); the plant from `GuiState.world.colony_plant`, which
//! engine/frame_cards.rs copies from the data store on the frames that draw this page, and the ring's
//! air from `world.ship_air`, copied beside it (none before its first reading); the feed
//! from `world.power_ship` (every frame, for the HUD as well); the address from the ship's structure
//! (`build.ship_structure`). The colony chosen is kept in egui's memory while the app runs; it
//! starts at yours.
//!
//! ON A PHONE: the 3D world does not run there yet, so the page says which of its lines need it
//! (the address, the power meter and the air) and shows the rest, which read only data files.
//!
//! THE WEBSITE: /colony (web/pages/colony.html, colony-app.js) is an example of this page, read
//! only, from data/game_example.json (scripts/gen-game-example.js writes its `colonies` from the
//! same files): the switch, the widgets in this file's order, the plant, the planet, the market
//! (from the same market file) and the spaces with their words.
//!
//! COST: a few cards of a few lines, and on Earth a table of some forty rows, on frames the app
//! draws anyway; the files are read again only when saved; the address is one search of the ship's
//! zones for your home's street, only while this page shows the colony your home is in.

use egui::{Align2, FontId, RichText, Sense, Ui, Vec2};
use humanity_core::amount::mass_words;
use humanity_core::i18n::{fill, t, t_dyn, t_marked, tf, tn};
use humanity_core::platform::device::{self, Capability};
use humanity_systems::ship_air::{words as air_words, ShipAirStatus};
use humanity_terrain::planet::PlanetDef;
use serde::Deserialize;

use crate::gui::kept_json::{KeptJson, KeptJsonDir, KeptRon};
use crate::gui::model_view::load::thousands;
use crate::gui::theme::Theme;
use crate::gui::widgets::spec_sheet::{self, Thing};
use crate::gui::widgets::tint_section::{self, Tint};
use crate::gui::widgets::{self, cards};
use crate::gui::{GuiPage, GuiState, How};

pub(crate) mod market;

/// The widgets this page can draw, by the id `data/gui/colony.json` names them with: the code's own
/// list of kinds, like Your home's; which show, and in what order, is the file's.
pub const KINDS: &[&str] = &["where", "planet", "power", "air", "yard", "ways", "captain", "crew", "hangars", "trading", "market"];

/// One colony, as its file in `data/colonies/` gives it (its id is the file's name).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Colony {
    /// The key of its name in `data/i18n/en.json`.
    pub name: String,
    /// The key of its one line, which is also its button's hint.
    pub about: String,
    /// What kind of place it is: which widgets fit it ([`fits`]).
    pub kind: Kind,
    /// True for the colony every new home starts in.
    #[serde(default)]
    pub first_home: bool,
    /// A planet colony's planet file under `data/`, the one the game draws it from.
    #[serde(default)]
    pub planet: Option<String>,
    /// The market file under `data/` the colony keeps, if it has one (`colony/market.rs`).
    #[serde(default)]
    pub market: Option<String>,
}

/// What kind of place a colony is.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A ship, like the mothership: its power plant, captain, crew and hangars.
    Ship,
    /// A planet, like Earth: its planet's facts.
    Planet,
}

/// Whether the widget `id` fits `colony`: what a widget can draw depends on what it reads, so this
/// is the code's rule, not the files'. The power card reads the mothership's plant
/// (`world.colony_plant`, from data/ship_power.ron), the air card a ring's air (`world.ship_air`), the
/// yard card the ship's yard (`world.yard`), and the captain, crew and hangars are a ship's;
/// the planet card reads a planet file and the market card the colony's market file; where your home
/// is, the way to the Map and trading between players fit any colony.
pub fn fits(id: &str, colony: &Colony) -> bool {
    match id {
        "power" | "air" | "yard" | "captain" | "crew" | "hangars" => colony.kind == Kind::Ship,
        "planet" => colony.kind == Kind::Planet,
        "market" => colony.market.is_some(),
        _ => true,
    }
}

/// The colonies in the switch's order: yours (the first file, A to Z, that new homes start in)
/// first, then the rest A to Z by name. The bool says which is yours.
pub fn ordered(items: &[(String, Colony)]) -> Vec<(&str, &Colony, bool)> {
    let yours = items.iter().position(|(_, c)| c.first_home);
    let mut rest: Vec<(&str, &Colony, bool)> = items
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != yours)
        .map(|(_, (id, c))| (id.as_str(), c, false))
        .collect();
    rest.sort_by_key(|(_, c, _)| t_dyn(&c.name).to_lowercase());
    let mut out: Vec<(&str, &Colony, bool)> = yours.map(|i| (items[i].0.as_str(), &items[i].1, true)).into_iter().collect();
    out.extend(rest);
    out
}

/// The page's layout file, as written.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Layout {
    /// The least width of a widget's card, points: as many stand across as fit.
    pub card_width: f32,
    /// The widgets, in order across and then down.
    pub widgets: Vec<Slot>,
}

/// One widget's place in the list.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Slot {
    /// Which widget ([`KINDS`]).
    pub id: String,
    /// False hides it.
    #[serde(default = "shown")]
    pub show: bool,
    /// Its picture beside its heading, any emoji (drawn from the app's emoji pictures); empty for
    /// none.
    #[serde(default)]
    pub icon: String,
    /// True gives its card the page's whole width, under the cards listed before it.
    #[serde(default)]
    pub wide: bool,
}

fn shown() -> bool {
    true
}

/// The ids in `layout` this version cannot draw, or that it lists twice: said on the page and in
/// the log, never silently dropped.
pub fn refused(layout: &Layout) -> Vec<String> {
    let mut seen: Vec<&str> = Vec::new();
    let mut bad = Vec::new();
    for s in &layout.widgets {
        if !KINDS.contains(&s.id.as_str()) || seen.contains(&s.id.as_str()) {
            bad.push(s.id.clone());
        }
        seen.push(&s.id);
    }
    bad
}

/// A widget's words by key: its heading, its hint, and for a space the line saying what will be
/// there. Keys are `&'static str` so the hint lint and the held-keys check can read them.
fn words(id: &str) -> (&'static str, &'static str, Option<&'static str>) {
    match id {
        "where" => ("colony.where", "colony.where_hint", None),
        "planet" => ("colony.planet", "colony.planet_hint", None),
        "power" => ("colony.power", "colony.power_hint", None),
        "air" => ("colony.air", "colony.air_hint", None),
        "yard" => ("colony.yard", "colony.yard_hint", None),
        "ways" => ("colony.ways", "colony.ways_hint", None),
        "trading" => ("colony.trading", "colony.trading_hint", None),
        "market" => ("colony.market", "colony.market_hint", None),
        "captain" => ("colony.captain", "colony.captain_hint", Some("colony.captain_empty")),
        "crew" => ("colony.crew", "colony.crew_hint", Some("colony.crew_empty")),
        _ => ("colony.hangars", "colony.hangars_hint", Some("colony.hangars_empty")),
    }
}

// reuse: site: the page's layout file, read again when its modified time changes; with the "turn
// off all reuse" switch off, read every frame (gui/kept_json.rs).
static LAYOUT: KeptJson<Layout> = KeptJson::new("gui/colony.json");

// reuse: site: the colonies' files, read again when one is added, removed or saved; with the "turn
// off all reuse" switch off, read every frame (gui/kept_json.rs).
static COLONIES: KeptJsonDir<Colony> = KeptJsonDir::new("colonies");

// reuse: site: the planet file of the colony shown, read again when it is saved or another colony's
// is asked for; with the "turn off all reuse" switch off, read every frame (gui/kept_json.rs).
static PLANET: KeptRon<PlanetDef> = KeptRon::new();

/// Where egui's memory keeps the id of the colony chosen at the top, while the app runs.
fn chosen_id() -> egui::Id {
    egui::Id::unique("colony_page_chosen")
}

/// Show the colony whose file is `id`.json, as pressing its button does.
pub(crate) fn choose(ctx: &egui::Context, id: String) {
    ctx.data_mut(|d| d.insert_temp(chosen_id(), id));
}

/// Earth's standard gravity, m/s² (defined by the CGPM in 1901): what "times Earth's" compares to.
const EARTH_G: f32 = 9.80665;

/// This page's name to `widgets::jump`, which goes to a card and outlines it a moment.
const JUMP: &str = "colony";

/// What a press on the page asked for, done after the panel is drawn.
enum Press {
    /// Open the Map, whose Find and Directions find the colony's places.
    Map,
    /// Show this colony.
    Choose(String),
    /// Send this many grams of metal from home storage to the yard.
    Give(u32),
    /// Open the ship's spec sheet, under this name (a key).
    Sheet(String),
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // Opened at a card (`GuiState::go_colony_at`): the page scrolls there and outlines it.
    if let Some(card) = state.shell.colony_focus.take() {
        widgets::jump::to(ctx, JUMP, card);
    }
    let mut press = None;
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
            // A finger's flick keeps the page going (widgets/fling.rs).
            let reduce = state.prefs.settings.reduce_motion;
            widgets::fling::vertical(ui, "colony_page", reduce, egui::ScrollArea::vertical().id_salt("colony_page").auto_shrink([false, false]), |ui| {
                press = draw_page(ui, theme, state);
            });
        })
    });
    match press {
        Some(Press::Map) => state.go(GuiPage::Maps, How::From),
        Some(Press::Choose(id)) => choose(ctx, id),
        Some(Press::Give(grams)) => state.acting.pending_yard_gift = Some(grams),
        Some(Press::Sheet(name)) => spec_sheet::open(&mut state.shell.spec_sheet, Thing::Ship(None), &name, false),
        None => {}
    }
}

fn draw_page(ui: &mut Ui, theme: &Theme, state: &mut GuiState) -> Option<Press> {
    widgets::section_header(ui, theme, t("colony.title"));
    widgets::glossary_note(ui, theme, "colony.lead");
    ui.add_space(theme.spacing_sm);
    // The address and the power meter read the 3D world running on this device, which phones do not
    // run yet (the hardware-notice rule: say what it needs and what works instead); the rest reads
    // data files and shows.
    if !device::has(Capability::World3d) {
        widgets::alert(ui, theme, widgets::AlertKind::Info, t("colony.phone"));
    }
    let colonies = COLONIES.get();
    if !colonies.unread.is_empty() {
        widgets::alert(ui, theme, widgets::AlertKind::Warning, &tf("colony.colonies_unread", &[("files", &colonies.unread.join(t("common.long_list_separator")))]));
    }
    let order = ordered(&colonies.items);
    if order.is_empty() {
        widgets::alert(ui, theme, widgets::AlertKind::Error, t("colony.colonies_none"));
        return None;
    }
    // The colony chosen, kept while the app runs; yours (the first) until another is pressed, and
    // again if the one chosen is gone.
    let kept: Option<String> = ui.ctx().data(|d| d.get_temp(chosen_id()));
    let (chosen, colony, yours) = kept.and_then(|k| order.iter().find(|(id, _, _)| *id == k).copied()).unwrap_or(order[0]);
    let mut press = None;
    // The switch: every colony, yours marked, each button's hint its line.
    ui.horizontal_wrapped(|ui| {
        for (id, c, is_yours) in &order {
            let name = t_dyn(&c.name);
            let label = if *is_yours { fill(t("colony.switch_yours"), &[("name", &name)]) } else { name.to_string() };
            if widgets::Button::tab(&label, *id == chosen).hint_dyn(&c.about).show(ui, theme) && *id != chosen {
                press = Some(Press::Choose(id.to_string()));
            }
        }
    });
    ui.add_space(theme.spacing_xs);
    line(ui, theme, t_dyn(&colony.about));
    // The ship's spec sheet: a model of it to turn, and its numbers (docs/design/spec-sheets.md).
    if colony.kind == Kind::Ship {
        ui.add_space(theme.spacing_xs);
        if widgets::Button::secondary(t("spec_sheet.open")).hint("spec_sheet.open_hint").show(ui, theme) {
            press = Some(Press::Sheet(colony.name.clone()));
        }
    }
    ui.add_space(theme.spacing_sm);
    let Some(layout) = LAYOUT.get() else {
        widgets::alert(ui, theme, widgets::AlertKind::Error, t("colony.layout_unread"));
        return None;
    };
    let bad = refused(&layout);
    if !bad.is_empty() {
        widgets::alert(ui, theme, widgets::AlertKind::Warning, &tf("colony.layout_refused", &[("ids", &bad.join(t("common.list_separator")))]));
    }
    let mut seen: Vec<&str> = Vec::new();
    let shown: Vec<&Slot> = layout
        .widgets
        .iter()
        .filter(|s| {
            let first = !seen.contains(&s.id.as_str());
            seen.push(&s.id);
            s.show && first && KINDS.contains(&s.id.as_str()) && fits(&s.id, colony)
        })
        .collect();
    if shown.is_empty() {
        return press;
    }
    let gap = theme.spacing_md;
    // The cards side by side, as many as fit, and each wide one on a line of its own.
    for run in shown.chunk_by(|a, b| !a.wide && !b.wide) {
        let across = if run[0].wide { 1 } else { cards::columns_for(ui.available_width().max(1.0), layout.card_width, gap, run.len()).clamp(1, run.len()) };
        ui.columns(across, |cols| {
            for (i, slot) in run.iter().enumerate() {
                let ui = &mut cols[i % across];
                if let Some(p) = widget(ui, theme, state, slot, colony, yours) {
                    press = Some(p);
                }
                ui.add_space(gap);
            }
        });
    }
    press
}

/// One widget's card: its tint, its heading with its picture and hint, then its body. `colony` is
/// the colony shown and `yours` whether your home is in it.
fn widget(ui: &mut Ui, theme: &Theme, state: &mut GuiState, slot: &Slot, colony: &Colony, yours: bool) -> Option<Press> {
    let id = slot.id.as_str();
    let (title, hint, empty) = words(id);
    let tint = match id {
        "where" => Tint::Green,
        "planet" => Tint::Magenta,
        "power" => Tint::Red,
        "yard" => Tint::Magenta,
        "ways" => Tint::Blue,
        "captain" | "crew" | "market" => Tint::Yellow,
        _ => Tint::Cyan,
    };
    let mut press = None;
    let top = ui.cursor().min;
    tint_section::frame(ui, theme, tint, |ui| {
        ui.set_min_width(ui.available_width());
        widgets::with_hint(ui, hint, |ui| {
            ui.horizontal(|ui| {
                if !slot.icon.is_empty() {
                    let size = theme.font_size_heading * 1.2;
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
                    widgets::emoji::text(ui.painter(), r.center(), Align2::CENTER_CENTER, &slot.icon, FontId::proportional(size * 0.86), theme.text_primary());
                }
                ui.add(egui::Label::new(RichText::new(t(title)).size(theme.font_size_heading).strong().color(theme.text_primary())).selectable(false));
            })
        });
        ui.add_space(theme.spacing_xs);
        match id {
            "where" => where_you_live(ui, theme, state, colony, yours),
            "planet" => planet(ui, theme, colony),
            "power" => power(ui, theme, state),
            "air" => air(ui, theme, state.world.ship_air.as_ref()),
            "yard" => press = yard(ui, theme, state.world.yard.as_ref()),
            "ways" => {
                line(ui, theme, t(if colony.kind == Kind::Planet { "colony.ways_lead_planet" } else { "colony.ways_lead" }));
                ui.add_space(theme.spacing_xs);
                if widgets::Button::primary(t("colony.ways_open")).hint("colony.ways_open_hint").show(ui, theme) {
                    press = Some(Press::Map);
                }
            }
            "trading" => super::trading::card::draw(ui, theme, state),
            "market" => {
                if let Some(rel) = colony.market.as_deref() {
                    market::draw(ui, theme, rel);
                }
            }
            // The spaces other lanes fill: what will be here, and that nothing is yet.
            _ => line(ui, theme, empty.map(t).unwrap_or_default()),
        }
    });
    let drawn = egui::Rect::from_min_max(top, egui::pos2(top.x + ui.available_width(), ui.cursor().min.y));
    widgets::jump::mark(ui, theme, JUMP, id, drawn);
    press
}

/// Whether your home is in the colony shown, and in a ship colony its address there (a home on a
/// planet has no address until homes can stand on one).
fn where_you_live(ui: &mut Ui, theme: &Theme, state: &GuiState, colony: &Colony, yours: bool) {
    if !yours {
        line(ui, theme, t("colony.where_elsewhere"));
        return;
    }
    line(ui, theme, t("colony.where_here"));
    if colony.kind != Kind::Ship {
        return;
    }
    let Some(ship) = state.build.ship_structure.as_ref() else {
        line(ui, theme, t("colony.where_unknown"));
        return;
    };
    match ship.home_plot() {
        Some(plot) => line(ui, theme, &tf("colony.where_address", &[("address", &humanity_ship::finds::address(ship, plot))])),
        None if ship.home_is_away() => line(ui, theme, t("colony.where_away")),
        None => line(ui, theme, t("colony.where_unknown")),
    }
}

/// A planet colony's size, gravity and day, read from the planet file the game draws it from.
fn planet(ui: &mut Ui, theme: &Theme, colony: &Colony) {
    let Some(rel) = colony.planet.as_deref() else {
        line(ui, theme, t("colony.planet_none"));
        return;
    };
    let Some(def) = PLANET.get(rel) else {
        line(ui, theme, &tf("colony.planet_unread", &[("file", &format!("data/{rel}"))]));
        return;
    };
    for words in planet_lines(&def) {
        line(ui, theme, &words);
    }
}

/// The planet card's lines, from a planet's file: across in km, gravity against Earth's, the day in
/// hours.
fn planet_lines(def: &PlanetDef) -> [String; 3] {
    let km = thousands((def.radius * 2.0 / 1000.0).round() as usize);
    let hours = def.rotation_period / 3600.0;
    let hours = if (hours - hours.round()).abs() < 0.05 { format!("{:.0}", hours) } else { format!("{:.1}", hours) };
    [
        tf("colony.planet_size", &[("km", &km)]),
        tf("colony.planet_gravity", &[("g", &format!("{:.2}", def.gravity)), ("times", &format!("{:.2}", def.gravity / EARTH_G))]),
        tf("colony.planet_day", &[("hours", &hours)]),
    ]
}

/// The colony's reactors and your home's tie to them: what one is and how many homes share it, how
/// many this ship has, then the meter.
fn power(ui: &mut Ui, theme: &Theme, state: &GuiState) {
    match &state.world.colony_plant {
        Some(plant) => {
            let mw = |w: f64| thousands((w / 1.0e6).round() as usize);
            let kind = humanity_core::data_words::said(&["ship_power.ron"], &plant.reactor);
            line(ui, theme, &tf("colony.power_plant", &[("homes", &thousands(plant.homes_a_reactor as usize)), ("plant", &kind), ("mw", &mw(plant.watts_each))]));
            line(ui, theme, &tf("colony.power_plant_count", &[("homes", &thousands(plant.homes as usize)), ("n", &thousands(plant.reactors as usize)), ("mw", &mw(plant.watts()))]));
        }
        None => line(ui, theme, t("colony.power_no_plant")),
    }
    let feed = &state.world.power_ship;
    if !feed.fed {
        line(ui, theme, t("colony.power_off"));
        return;
    }
    line(ui, theme, &tf("colony.power_now", &[("drawn", &format!("{:.0}", feed.drawn_w)), ("returned", &format!("{:.0}", feed.returned_w))]));
    line(ui, theme, &fill(t_marked("colony.power_totals"), &[("drawn", &format!("{:.1}", feed.drawn_wh / 1000.0)), ("returned", &format!("{:.1}", feed.returned_wh / 1000.0))]));
}

/// The air of the ring your home is on: how it stands (the word in its colour, and why), what comes
/// next while something has failed, the readings, then who takes carbon dioxide in and who gives it
/// back, each with a bar against the largest of them.
fn air(ui: &mut Ui, theme: &Theme, air: Option<&ShipAirStatus>) {
    let Some(air) = air else {
        line(ui, theme, t("colony.air_none"));
        return;
    };
    let colour = match air.state {
        air_words::GOOD => theme.success(),
        air_words::WATCH => theme.warning(),
        _ => theme.danger(),
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t(air.state)).size(theme.font_size_body).strong().color(colour));
        ui.label(RichText::new(tf("colony.air_ring", &[("n", &air.ring.to_string())])).size(theme.font_size_body).color(theme.text_muted()));
    });
    line(ui, theme, t(air.reason));
    if let Some(next) = air_next(air) {
        line(ui, theme, &next);
    }
    ui.add_space(theme.spacing_xs);
    for (label, value) in hole_readings(air).into_iter().chain(air_readings(air)) {
        widgets::detail_row(ui, theme, label, &value);
    }
    let most = air.takes_in.iter().chain(&air.gives_back).map(|f| f.kg_day).fold(0.0_f32, f32::max);
    for (title, flows) in [("colony.air_takes_in", &air.takes_in), ("colony.air_gives_back", &air.gives_back)] {
        if flows.is_empty() {
            continue;
        }
        ui.add_space(theme.spacing_xs);
        line(ui, theme, t(title));
        for f in flows {
            widgets::detail_row(ui, theme, t(f.key), &tf("colony.air_each_day", &[("mass", &mass_words(f64::from(f.kg_day) * 1000.0))]));
            widgets::cover_tile::thin_bar(ui, theme, f.kg_day / most.max(1.0), ui.available_width());
        }
    }
}

/// The yard: the sector it is on with a bar for the whole ring, what comes in and what is laid, what sets its pace,
/// then what your home gave, with a press for one tonne and one for ten.
fn yard(ui: &mut Ui, theme: &Theme, yard: Option<&humanity_systems::yard::Shown>) -> Option<Press> {
    let Some(y) = yard else {
        line(ui, theme, t("yard.none"));
        return None;
    };
    for words in yard_lines(y) {
        line(ui, theme, &words);
    }
    widgets::cover_tile::thin_bar(ui, theme, (y.laid_t / y.ring_t) as f32, ui.available_width());
    ui.add_space(theme.spacing_xs);
    for (label, value) in yard_readings(y) {
        widgets::detail_row(ui, theme, label, &value);
    }
    ui.add_space(theme.spacing_xs);
    line(ui, theme, &yard_given(y));
    let mut press = None;
    ui.horizontal_wrapped(|ui| {
        for tonnes in [1_u32, 10] {
            let grams = tonnes * 1_000_000;
            let words = tf("yard.give", &[("n", &mass_words(f64::from(grams)))]);
            if widgets::Button::secondary(&words).hint("yard.give_hint").disabled(y.to_give_g < u64::from(grams)).show(ui, theme) {
                press = Some(Press::Give(grams));
            }
        }
    });
    press
}

/// Tonnes in words, a million of them in the language's own (`37.2 million t`).
fn big_tonnes(n: f64) -> String {
    tf("yard.tonnes", &[("n", &market::big(n))])
}

/// What the yard is doing, and the rings it has finished once there is one.
fn yard_lines(y: &humanity_systems::yard::Shown) -> Vec<String> {
    let now = tf("yard.now", &[("sector", &y.sector), ("of", &y.sectors), ("laid", &big_tonnes(y.laid_t)), ("ring", &big_tonnes(y.ring_t))]);
    let built = (y.built > 0).then(|| tn("yard.built", i64::from(y.built), &[]));
    built.into_iter().chain([now]).collect()
}

/// The yard's readings, each with its name.
fn yard_readings(y: &humanity_systems::yard::Shown) -> [(&'static str, String); 5] {
    [
        (t("yard.laid"), tf("yard.an_hour", &[("t", &big_tonnes(y.t_an_hour))])),
        (t("yard.rock"), tf("yard.loads", &[("t", &big_tonnes(y.load_t)), ("h", &format!("{:.1}", y.load_every_h))])),
        (t("yard.asteroid"), tf("yard.asteroid_wide", &[("m", &format!("{:.0}", y.asteroid_m))])),
        (t("yard.limit"), tf(y.limit.words(), &[("gw", &format!("{:.0}", y.power_gw))])),
        (t("yard.left"), tn("your_home.span_days", y.days_left.ceil() as i64, &[])),
    ]
}

/// What your home gave, as hull, or how to give.
fn yard_given(y: &humanity_systems::yard::Shown) -> String {
    if y.given_t <= 0.0 {
        return t("yard.given_none").to_string();
    }
    let m2 = if y.given_m2 < 10.0 { format!("{:.1}", y.given_m2) } else { thousands(y.given_m2.round() as usize) };
    tf("yard.given", &[("t", &mass_words(y.given_t * 1e6)), ("m2", &m2)])
}

/// What the air comes to next if nobody mends what has failed: in days, or in hours when it is less
/// than two days away.
fn air_next(air: &ShipAirStatus) -> Option<String> {
    let next = air.next?;
    let (key, n) = if next.days < 2.0 { ("colony.air_next_hours", next.days * 24.0) } else { ("colony.air_next_days", next.days) };
    Some(tf(key, &[("line", &t(next.line)), ("n", &format!("{:.0}", n.max(1.0)))]))
}

/// What a hole has done to the ring, each with its name; nothing on a whole ring.
fn hole_readings(air: &ShipAirStatus) -> Vec<(&'static str, String)> {
    let Some(h) = &air.hole else { return Vec::new() };
    // "hall-1-18" is the 18th hall of ring 1. A kind of part somebody added is said by its own name.
    let name = |part: &String| {
        let key = match part.split('-').next() {
            Some("hall") => "colony.air_hole_hall",
            Some("strip") => "colony.air_hole_strip",
            _ => return part.clone(),
        };
        tf(key, &[("n", &part.rsplit('-').next().unwrap_or_default())])
    };
    let mut rows = Vec::new();
    if !h.parts.is_empty() {
        rows.push((t("colony.air_holed"), h.parts.iter().map(name).collect::<Vec<_>>().join(t("common.list_separator"))));
        rows.push((t("colony.air_going_out"), tf("colony.air_going_out_now", &[("t", &mass_words(f64::from(h.lost_t_h) * 1e6))])));
    }
    let usual = f64::from(h.pressure_kpa / humanity_core::ecs::components::SEA_LEVEL_KPA) * 100.0;
    rows.push((t("colony.air_pressure"), tf("colony.air_pressure_now", &[("n", &format!("{usual:.1}"))])));
    rows.push((t("colony.air_spare"), mass_words(f64::from(h.spare_t) * 1e6)));
    rows
}

/// The air's readings, each with its name: carbon dioxide now and over the last whole day, oxygen,
/// humidity and methane.
fn air_readings(air: &ShipAirStatus) -> [(&'static str, String); 4] {
    let ppm = |n: f32| thousands(n.round().max(0.0) as usize);
    [
        (t("colony.air_co2"), tf("colony.air_co2_now", &[("now", &ppm(air.co2_ppm)), ("low", &ppm(air.co2_low_ppm)), ("high", &ppm(air.co2_high_ppm))])),
        (t("colony.air_oxygen"), tf("colony.air_share", &[("n", &format!("{:.1}", air.o2_pct))])),
        (t("colony.air_humidity"), tf("colony.air_percent", &[("n", &format!("{:.0}", air.humidity * 100.0))])),
        (t("colony.air_methane"), tf("colony.air_ppm", &[("n", &format!("{:.1}", air.methane_ppm))])),
    ]
}

/// One line of a card, its [[terms]] marked for their glossary cards.
fn line(ui: &mut Ui, theme: &Theme, words: &str) {
    widgets::glossary_words(ui, theme, words, theme.font_size_body, theme.text_secondary());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Layout {
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/gui/colony.json")).expect("read data/gui/colony.json");
        serde_json::from_str(&text).expect("data/gui/colony.json reads")
    }

    /// The shipped file lists every widget once, so the page draws every one that fits a colony as it comes.
    #[test]
    fn the_shipped_layout_lists_every_widget_once() {
        let layout = shipped();
        assert!(refused(&layout).is_empty(), "nothing refused: {:?}", refused(&layout));
        for k in KINDS {
            assert!(layout.widgets.iter().any(|s| s.id == *k), "data/gui/colony.json lists {k}");
        }
        assert!(layout.card_width >= 200.0, "a card wide enough to read");
    }

    /// A widget this version cannot draw, or one listed twice, is named, so a typo is said rather
    /// than silently dropped.
    #[test]
    fn an_unknown_or_repeated_widget_is_refused() {
        let mut layout = shipped();
        for id in ["power", "harbour"] {
            layout.widgets.push(Slot { id: id.into(), show: true, icon: String::new(), wide: false });
        }
        assert_eq!(refused(&layout), vec!["power".to_string(), "harbour".to_string()]);
    }

    /// The shipped colonies, each file in data/colonies/ read as the page reads it.
    fn colonies() -> Vec<(String, Colony)> {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/colonies");
        let mut names: Vec<String> = std::fs::read_dir(&dir).expect("data/colonies/").map(|e| e.expect("entry").file_name().to_string_lossy().to_string()).filter(|n| n.ends_with(".json")).collect();
        names.sort();
        names
            .iter()
            .map(|n| {
                let text = std::fs::read_to_string(dir.join(n)).expect("read a colony file");
                let c: Colony = serde_json::from_str(&text).unwrap_or_else(|e| panic!("data/colonies/{n} reads: {e}"));
                (n.trim_end_matches(".json").to_string(), c)
            })
            .collect()
    }

    /// The operator's two colonies (2026-12-21): Earth, a planet read from the game's own Earth file,
    /// and the mothership, a ship, the one new homes start in, shown first.
    #[test]
    fn earth_and_the_mothership_ship_as_colonies_with_the_mothership_first() {
        let all = colonies();
        let order = ordered(&all);
        let ids: Vec<&str> = order.iter().map(|(id, _, _)| *id).collect();
        assert_eq!(ids, vec!["mothership", "earth"], "yours first, then the rest A to Z");
        assert!(order[0].2 && !order[1].2, "the mothership is marked as yours, Earth not");
        assert_eq!(all.iter().filter(|(_, c)| c.first_home).count(), 1, "one colony new homes start in");
        let earth = &order[1].1;
        assert_eq!(earth.kind, Kind::Planet);
        assert_eq!(earth.planet.as_deref(), Some("planets/earth.ron"), "the in-game Earth's file");
        assert_eq!(earth.market.as_deref(), Some("market/earth.json"), "the real world's market");
        assert_eq!(order[0].1.market, None, "the mothership keeps no market yet");
        assert_eq!(order[0].1.kind, Kind::Ship);
    }

    /// Every colony's name and line have words, and a planet colony's planet file reads as the game
    /// reads it, so the planet card shows its facts.
    #[test]
    fn every_colony_has_its_words_and_its_planet_file_reads() {
        for (id, c) in colonies() {
            for key in [&c.name, &c.about] {
                assert_ne!(t_dyn(key), key.as_str(), "{id}: {key} has words in data/i18n/en.json");
            }
            assert_eq!(c.kind == Kind::Planet, c.planet.is_some(), "{id}: a planet colony names its planet file, a ship none");
            if let Some(rel) = &c.planet {
                let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(rel)).unwrap_or_else(|e| panic!("{id}: data/{rel}: {e}"));
                let def: PlanetDef = ron::from_str(&text).unwrap_or_else(|e| panic!("{id}: data/{rel} reads as a planet: {e}"));
                let lines = planet_lines(&def);
                assert!(lines.iter().all(|l| !l.contains("{{")), "{id}: every planet line is filled: {lines:?}");
            }
        }
    }

    /// Earth's card says what the game's Earth file says: 12,742 km across, gravity 1.00 times
    /// Earth's, a 24-hour day.
    #[test]
    fn earths_card_reads_the_games_earth() {
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/planets/earth.ron")).expect("read data/planets/earth.ron");
        let def: PlanetDef = ron::from_str(&text).expect("earth.ron reads");
        let [size, gravity, day] = planet_lines(&def);
        assert!(size.contains("12,742 km"), "{size}");
        assert!(gravity.contains("1.00 times") && gravity.contains("9.81"), "{gravity}");
        assert!(day.contains("24 hours"), "{day}");
    }

    /// A ship's cards are its own and a planet's its own; where your home is and the Map fit both.
    #[test]
    fn which_widgets_fit_each_kind() {
        let of = |kind, market: Option<&str>| Colony { name: String::new(), about: String::new(), kind, first_home: false, planet: None, market: market.map(str::to_string) };
        let (ship, planet) = (of(Kind::Ship, None), of(Kind::Planet, None));
        for id in ["power", "air", "captain", "crew", "hangars"] {
            assert!(fits(id, &ship) && !fits(id, &planet), "{id} is a ship's");
        }
        assert!(fits("planet", &planet) && !fits("planet", &ship));
        for id in ["where", "ways", "trading"] {
            assert!(fits(id, &ship) && fits(id, &planet), "{id} fits any colony");
        }
        for kind in [Kind::Ship, Kind::Planet] {
            assert!(fits("market", &of(kind, Some("market/earth.json"))) && !fits("market", &of(kind, None)), "the market card needs a market file");
        }
    }

    /// The website's example (data/game_example.json, scripts/gen-game-example.js) lists the
    /// colonies in this page's order, each with the shown widgets this page's `fits` gives it: the
    /// generator's copy of the rule says what this one says.
    #[test]
    fn the_website_example_fits_as_the_desktop_does() {
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/game_example.json")).expect("read data/game_example.json");
        let example: serde_json::Value = serde_json::from_str(&text).expect("game_example.json reads");
        let layout = shipped();
        let all = colonies();
        let order = ordered(&all);
        let listed = example["colonies"].as_array().expect("the example lists its colonies");
        assert_eq!(listed.len(), order.len(), "one entry per colony");
        for ((id, c, yours), e) in order.iter().zip(listed) {
            assert_eq!(e["id"].as_str(), Some(*id), "the example's order is this page's");
            assert_eq!(e["yours"].as_bool(), Some(*yours), "{id}: marked yours the same");
            let want: Vec<&str> = layout.widgets.iter().filter(|s| s.show && fits(&s.id, c)).map(|s| s.id.as_str()).collect();
            let got: Vec<&str> = e["widgets"].as_array().expect("widgets").iter().filter_map(|w| w.as_str()).collect();
            assert_eq!(got, want, "{id}: the example shows the widgets this page shows");
        }
    }

    /// With no colony new homes start in, none is marked yours and all stand A to Z.
    #[test]
    fn with_no_first_home_none_is_yours() {
        let mut all = colonies();
        for (_, c) in &mut all {
            c.first_home = false;
        }
        let order = ordered(&all);
        assert!(order.iter().all(|(_, _, yours)| !yours));
        assert_eq!(order.iter().map(|(id, _, _)| *id).collect::<Vec<_>>(), vec!["earth", "mothership"], "Earth before The mothership, A to Z");
    }

    /// A ring's air with its dryers stopped, as `humanity_systems::ship_air` publishes one.
    fn damp_air() -> ShipAirStatus {
        use humanity_systems::ship_air::{AirFlow, AirNext};
        ShipAirStatus {
            ring: 3,
            state: air_words::WATCH,
            reason: air_words::CONDENSERS,
            next: Some(AirNext { line: air_words::LINE_FOG, days: 0.17 }),
            co2_ppm: 1_402.6,
            co2_low_ppm: 361.0,
            co2_high_ppm: 1_444.0,
            o2_pct: 20.94,
            humidity: 0.857,
            methane_ppm: 1.93,
            hole: None,
            takes_in: vec![AirFlow { key: air_words::BY_PLANTS, kg_day: 710_000.0 }],
            gives_back: vec![AirFlow { key: air_words::BY_SOIL, kg_day: 690_000.0 }, AirFlow { key: air_words::BY_PEOPLE, kg_day: 13_300.0 }],
        }
    }

    /// The air card's words: the readings as people say them, and what is next in hours when it is
    /// close and in days when it is not.
    #[test]
    fn the_air_card_says_its_readings_and_what_is_next() {
        let mut air = damp_air();
        let said: Vec<String> = air_readings(&air).into_iter().map(|(label, value)| format!("{label}: {value}")).collect();
        assert_eq!(
            said,
            vec![
                "Carbon dioxide: 1,403 ppm now, 361 to 1,444 over the last day",
                "Oxygen: 20.9% of the air",
                "Humidity: 86%",
                "Methane: 1.9 ppm",
            ]
        );
        assert_eq!(air_next(&air).as_deref(), Some("Next, if nobody mends it: fog. Hours until then: about 4."));
        air.next.as_mut().unwrap().days = 11.6;
        assert_eq!(air_next(&air).as_deref(), Some("Next, if nobody mends it: fog. Days until then: about 12."));
        air.next = None;
        assert_eq!(air_next(&air), None, "nothing has failed, so nothing is next");
        assert!(hole_readings(&air).is_empty(), "a whole ring says nothing of holes");
    }

    /// A HOLED RING'S CARD says where, how fast, how thin the air is and what is left to spare; patched, only the
    /// last two. Seen red 2026-12-22 with a patched hole still said to let air out:
    /// "left: ["Holed: ", "Going out: 8,140 t an hour", "Pressure: 96.0% of the usual", "Spare air left: 12,400 t"]".
    #[test]
    fn the_air_card_says_where_the_ship_is_holed() {
        let mut air = damp_air();
        air.hole = Some(humanity_systems::ship_air::HoleFigures { parts: vec!["hall-1-18".into(), "strip-1-9".into()], pressure_kpa: 97.3, lost_t_h: 8_140.0, spare_t: 12_400.0 });
        let said = |air: &ShipAirStatus| hole_readings(air).into_iter().map(|(l, v)| format!("{l}: {v}")).collect::<Vec<_>>();
        assert_eq!(said(&air)[..2], ["Holed: hangar hall 18, strip 9", "Going out: 8,140 t an hour"]);
        assert_eq!(said(&air)[2..], ["Pressure: 96.0% of the usual", "Spare air left: 12,400 t"]);
        air.hole.as_mut().unwrap().parts.clear();
        assert_eq!(said(&air), ["Pressure: 96.0% of the usual", "Spare air left: 12,400 t"]);
    }

    /// THE YARD'S CARD: the sector and the tonnes in words, what sets the pace, and what the home gave as hull.
    #[test]
    fn the_yard_card_says_how_far_the_ring_is_and_what_your_home_gave() {
        use humanity_systems::yard::{Limit, Shown};
        let mut y = Shown {
            built: 0,
            sector: 12,
            sectors: 134,
            laid_t: 3.0e7,
            ring_t: 3.48e8,
            t_an_hour: 39_583.0,
            days_left: 334.7,
            limit: Limit::Power,
            load_every_h: 2.49,
            load_t: 100_000.0,
            asteroid_m: 543.0,
            power_gw: 57.0,
            given_t: 0.0,
            given_m2: 0.0,
            to_give_g: 0,
        };
        assert_eq!(yard_lines(&y), ["The yard is laying sector 12 of 134 of the ship's next ring: 30 million t of 348 million t."]);
        assert!(yard_readings(&y).iter().any(|(_, v)| v.contains("57 GW")), "what sets its pace: {:?}", yard_readings(&y));
        assert_eq!(yard_readings(&y)[4].1, "335 days");
        assert!(yard_given(&y).contains("home storage"), "how to give: {}", yard_given(&y));
        (y.built, y.given_t, y.given_m2) = (2, 12.0, 12.0 / 4.65);
        assert_eq!(yard_lines(&y).len(), 2, "the rings finished are said too");
        assert_eq!(yard_given(&y), "Your home has given 12 t of metal: 2.6 square metres of the ring's hull.");
    }

    /// Every widget has its heading, its hint and, for a space, its line, all in the word file.
    #[test]
    fn every_widget_has_its_words() {
        for k in KINDS {
            let (title, hint, empty) = words(k);
            assert!(title.ends_with(k), "{k}'s heading is its own: {title}");
            for key in [Some(title), Some(hint), empty].into_iter().flatten() {
                assert_ne!(t(key), key, "{key} has words in data/i18n/en.json");
            }
        }
    }
}
