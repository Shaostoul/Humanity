//! YOUR HOME (companion play rung 1, 2026-11-28; the dashboard, 2026-12-18; docs/design/companion-play.md
//! sections 7 and 11 and "The dashboard"): the whole home in the game on one page, under Play.
//!
//! WHY. The operator, 2026-11-24: "We also need to think of how players could do some gameplay
//! stuff in a non-3D game wise. Like tending to crops, equipment, or something else." His answer
//! to the plan's first question, 2026-11-28: "Sure.": the page is "Home" ("Your home" until 2026-12-30), under Game, because
//! it is the game (two-realities.md: the app's pages are real life, the game is reached through
//! Play). Today a home's parts are spread over Inventory (Garden, Mining), the Homes page (Animals,
//! the loops), the walk-up cards and the HUD; this is the one place they all show.
//!
//! WHERE YOU LIVE (2026-12-23): the map of the ship's homes, where a person picks which one is
//! theirs (pages/home_map.rs), first on the page and on the website's too. It reads what the ship
//! says and not the world on this device, so a phone has it as well.
//!
//! THE DASHBOARD (2026-12-18). The operator: "This your home page is just a long list. We have so
//! much empty space on the screen. ... Like each tower could be a widget with tower specs and 10
//! tiles representing the 10 slots on that line. ... Let's make use of all of the widgets we sensibly
//! can. Let's invent some new ones if we must." So the page is widgets across the whole width, in
//! the order the layout file says (`layout`, data/gui/your_home.ron, which the Arrange panel at the
//! top right edits):
//! - the STATUS BAND: a tile for each part of the home (`widgets::stat_tile`), its picture, name, one
//!   figure and its state in words; a click goes to that part's widget;
//! - NEEDS YOU IN THE WORLD: the hand jobs, grouped by job and kind of machine ("Aeroponic tower
//!   (16): 160 crops ripe to harvest"), each line going to its group on a click; never a button that
//!   does the job (section 3: the panel never does what needs a body);
//! - the CROPS, the whole width (`garden`): a group per kind of grow machine and a card per machine
//!   with a tile for each of its places (`widgets::tile_grid`);
//! - the rest in columns of cards that fill the width, each card under the one above: water (a tank's level,
//!   `widgets::level`), power (a battery's, and a pie of where the power comes from), air (each
//!   reading on its scale with its good band, `widgets::band_bar`), animals (a card each or a
//!   table, `herd::draw_rows_under_counts`), storage (bars), machines (with their controls), the drone
//!   (its trip's steps) and the loops (`home_loops::draw_home_loops`);
//! - and what stood on the Home plans page until 2027-01-01: how your house looks (home_outside.rs), and who lives here and
//!   may come in (household.rs).
//!
//! WHAT IT DRAWS FROM: the home's view, `GuiState.homes.home_view`, and its grow areas' tiles,
//! `GuiState.homes.home_tiles` (humanity_systems::home_view and its `tiles`, built by
//! engine/home_view.rs from the world on this computer, at most once a second while this page
//! shows).
//!
//! YOUR THINGS (2026-12-20, docs/design/top-menu-and-game-pages.md section 10, Play's second page:
//! "Home is where you wake and keep your things", the brief). The home's storage, garden, mining and
//! vehicles stood in the Avatar page's Your home column until that day; Avatar is you, and these are
//! your home's, so they came here as one widget, `things` ([`things`]): the inventory's own sections
//! (pages/inventory.rs `section`, with its `before` and `after`), side by side as many as fit at the
//! layout's card width, in the order the layout's `things` lists them. Avatar's "home" section, which
//! repeated this page's top line, status band and Needs you, went the same day. What opened Avatar at
//! one of them opens this page there (`GuiState::go_your_home_at`: a chest's Open storage, an asteroid
//! on the Maps page), scrolled to it and outlined. The Garden section's own buttons (plant, harvest,
//! hoe) came with it, so this page now holds hand jobs that the dashboard only lists (companion-play.md
//! section 3); one crops view with the hand jobs only where the character can do them is the end
//! point, left for the operator to choose (top-menu-and-game-pages.md section 10).
//!
//! ITS CONTROLS (rung 2, 2026-11-29): in the Machines widget, what each automated machine makes and
//! keeps, every switch and every thermostat, drawn by the same functions as the walk-up card's
//! (gui/home_acts.rs) and sent with the view's version through the one judge
//! (`humanity_systems::home_actions`), whose refusal shows under the top line. Only what the home's
//! machines can do is here (the operator, 2026-11-28); each widget where a person would look for a
//! hand job (harvesting, collecting, moving goods, refuelling) says it needs their character in the
//! world.
//!
//! ON A PHONE (CLAUDE.md, "Say plainly when a person's hardware cannot run something"): the 3D
//! world does not run on a phone yet (platforms.md A1), and this rung reads the home from the world
//! running on this device, so a phone has no home to show. The page says so, what works instead
//! (the desktop app) and what is coming (a server's home, rung 6; your own computer's, rung 9),
//! the way the Avatar page's banner shows the `Capability::World3d` notice. Laid out narrow (a desktop window
//! made small), the grid is one column and the status band two.
//!
//! THE WEBSITE (2026-12-20): an example of this page, read only, at /your-home (web/pages/your-home.html,
//! your-home-app.js, drawn by web/shared/game-example.js from data/game_example.json): in the layout
//! file's order, the home as the default start gives it where the status band stands, and Your
//! things. The live widgets wait for rung 12 (companion-play.md section 7), once a server sends the
//! view.
//!
//! THE SHIP STATUS PAGE folded into this page's power, water and air on 2026-12-19 (the operator,
//! 2026-11-28: "Sure."): the ship's power, water and air are those widgets' own figures, and the
//! Ship status page is gone.

use std::collections::HashMap;

use egui::{Align, Align2, FontId, Layout as Lay, Rect, RichText, Sense, Ui, UiBuilder, Vec2};
use humanity_core::i18n::{t, tf, tn};
use humanity_core::platform::device::{self, Capability};
use humanity_systems::crafting::auto_lines::AutoState;
use humanity_systems::home_actions::Act;
use humanity_systems::home_view::{AutoMachine, GrowArea, HomeView, Need, Rules};

use crate::gui::home_acts::{self, Surface};
use crate::gui::pages::{home_map, inventory, maps::search};
use crate::gui::theme::Theme;
use crate::gui::widgets::stat_tile::{self, Stat};
use crate::gui::widgets::tint_section::{self, Tint};
use crate::gui::widgets::{self, cards, Hint};
use crate::gui::{GuideTo, GuiState};

mod garden;
pub mod layout;
mod machines;
mod systems;

use layout::Layout;

/// A battery charge under which the power widget says the battery is low (the HUD's battery
/// line turns red at the same share, pages/hud.rs; the Ship status page's own).
const BATTERY_LOW_PCT: f32 = 20.0;
/// Days of stored water under which a home using more than it makes is running short.
const WATER_SHORT_DAYS: f32 = 1.0;
/// This page's name to `widgets::jump`, which goes to a widget and outlines it a moment.
const JUMP: &str = "your_home";

/// How a part of the home stands: its words' colour (never the colour alone: the words say it too).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standing {
    Good,
    Watch,
    Act,
}

fn colour(theme: &Theme, s: Standing) -> egui::Color32 {
    match s {
        Standing::Good => theme.success(),
        Standing::Watch => theme.warning(),
        Standing::Act => theme.danger(),
    }
}

/// The parts of the home a widget shows (the status band and Needs you are the page's own).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain {
    Crops,
    Animals,
    Water,
    Power,
    Air,
    Storage,
    Machines,
    Drone,
    Loops,
}

impl Domain {
    pub const ALL: [Domain; 9] = [Domain::Crops, Domain::Animals, Domain::Water, Domain::Power, Domain::Air, Domain::Storage, Domain::Machines, Domain::Drone, Domain::Loops];

    /// Its id: the layout file's, and the page's jump to it.
    pub fn id(self) -> &'static str {
        match self {
            Domain::Crops => "crops",
            Domain::Animals => "animals",
            Domain::Water => "water",
            Domain::Power => "power",
            Domain::Air => "air",
            Domain::Storage => "storage",
            Domain::Machines => "machines",
            Domain::Drone => "drone",
            Domain::Loops => "loops",
        }
    }

    /// The part a layout id names.
    pub fn from_id(id: &str) -> Option<Domain> {
        Domain::ALL.into_iter().find(|d| d.id() == id)
    }

    /// Its name, as its widget's heading shows it.
    pub fn title(self) -> &'static str {
        layout::name(self.id())
    }

    /// Its widget's colour (the page's tint sections before the dashboard, kept so the parts read
    /// apart at a glance; the heading always names it too).
    fn tint(self) -> Tint {
        match self {
            Domain::Crops | Domain::Loops => Tint::Green,
            Domain::Animals => Tint::Yellow,
            Domain::Water | Domain::Drone => Tint::Blue,
            Domain::Power => Tint::Red,
            Domain::Air | Domain::Machines => Tint::Cyan,
            Domain::Storage => Tint::Magenta,
        }
    }
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // Opened at a part (`GuiState::go_your_home_at`): the page scrolls there and outlines it.
    if let Some(part) = state.shell.your_home_focus.take() {
        jump_to(ctx, part);
    }
    // Your things' sections are the inventory's: what they need before the page draws (the Maps
    // page's asteroid opening its mining window) and what they asked for, applied after it.
    inventory::before(state);
    let mut acts = inventory::Acts::default();
    ctx.root_ui(|root| egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
        egui::ScrollArea::vertical().id_salt("your_home_page").auto_shrink([false, false]).show(ui, |ui| {
            draw_and_send(ui, theme, state, &mut acts);
        });
    }));
    inventory::after(ctx, theme, state, acts);
}

/// Draw the page and send what its controls set, each with the version of the view it was pressed
/// on, to the one judge (rung 2).
fn draw_and_send(ui: &mut Ui, theme: &Theme, state: &mut GuiState, acts: &mut inventory::Acts) {
    let mut sends: Vec<Act> = Vec::new();
    draw_page(ui, theme, state, &mut sends, acts);
    let seen_v = state.homes.home_view.as_ref().map(|v| v.version);
    for act in sends {
        state.homes.home_acts.send(Surface::Page, act, seen_v);
    }
}

fn draw_page(ui: &mut Ui, theme: &Theme, state: &mut GuiState, sends: &mut Vec<Act>, acts: &mut inventory::Acts) {
    let layout = layout::layout();
    let arranging = title_row(ui, theme, state);
    widgets::glossary_note(ui, theme, "your_home.lead");
    ui.add_space(theme.spacing_sm);
    // A guest in a shared world has no home aboard to run: that, and why (2026-12-27).
    if state.home_put_away() {
        widgets::card(ui, theme, |ui| {
            ui.set_min_width(ui.available_width());
            super::where_you_live::guest_lines(ui, theme, state);
            ui.add_space(theme.spacing_sm);
            super::where_you_live::own_home_here(ui, theme, state);
        });
        return;
    }
    if arranging {
        arrange_panel(ui, theme, &layout);
    }
    if !device::has(Capability::World3d) {
        // The home itself is in a 3D world this device cannot run; which one is yours is not, nor who may come in.
        if layout.shows("where") {
            where_you_live(ui, theme, state);
        }
        if layout.shows("household") {
            household(ui, theme, state);
        }
        widgets::alert(ui, theme, widgets::AlertKind::Info, t("your_home.phone"));
        return;
    }
    match state.homes.home_view.as_ref() {
        Some(view) => {
            top_line(ui, theme, state, view);
            home_acts::draw_refusal(ui, theme, state, Surface::Page);
            ui.add_space(theme.spacing_sm);
        }
        None => {
            ui.label(RichText::new(t("your_home.empty")).size(theme.font_size_body).color(theme.text_secondary()));
            ui.add_space(theme.spacing_sm);
        }
    }
    // The widgets in the layout file's order. The dashboard's read the home's view; Your things, the
    // map of the homes and Show your home change what GuiState holds, so they are drawn between the
    // runs of the others, and show even before the view is built (none comes from it).
    let shown: Vec<&layout::Slot> = layout.widgets.iter().filter(|s| s.show).collect();
    for run in shown.split_inclusive(|s| matches!(s.id.as_str(), "things" | "where" | "show" | "house" | "household")) {
        if let Some(view) = state.homes.home_view.as_ref() {
            dashboard(ui, theme, state, view, &layout, run, sends);
        }
        match run.last().map(|s| s.id.as_str()) {
            Some("things") => things(ui, theme, state, &layout, acts),
            Some("where") => where_you_live(ui, theme, state),
            // A copy of the home to walk through, and to put in #showcase (gui/home_look.rs).
            Some("show") => {
                let r = ui.scope(|ui| crate::gui::home_look::draw_card(ui, theme, state)).response.rect;
                mark_target(ui, theme, "show", r);
            }
            // Its roof, walls, fence and paint (2026-12-22, home_outside.rs).
            Some("house") => {
                let r = ui.scope(|ui| super::home_outside::draw_card(ui, theme, state)).response.rect;
                mark_target(ui, theme, "house", r);
            }
            Some("household") => household(ui, theme, state),
            _ => {}
        }
    }
}

/// Who may come in and live here (household.rs, ship homes 5b), beside which home of the start this world has
/// (where_you_live.rs): side by side where both fit. They stood on the Home plans page until 2027-01-01.
fn household(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let r = ui
        .scope(|ui| {
            widgets::cards::Grid::new("your_home_household").plain().min_width(460.0).max_columns(2).show(ui, theme, 2, |ui, i| {
                if i == 0 {
                    super::household::draw_card(ui, theme, state);
                } else {
                    super::where_you_live::draw_home_line(ui, theme, state);
                }
            });
        })
        .response
        .rect;
    mark_target(ui, theme, "household", r);
}

/// The map of the ship's homes, once the ship has said where they are; and, for a server's owner, their own home there.
fn where_you_live(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    if state.homes.home_map.ready() {
        let still = state.prefs.settings.reduce_motion;
        let r = ui.scope(|ui| home_map::draw(ui, theme, &mut state.homes.home_map, still)).response.rect;
        mark_target(ui, theme, "where", r);
    }
    super::where_you_live::own_home_here(ui, theme, state);
    ui.add_space(theme.spacing_md);
}

/// A run of the dashboard's widgets, in the layout file's order: the full-width ones where they
/// stand, the others gathered into columns of cards until the next full-width one.
fn dashboard(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, layout: &Layout, run: &[&layout::Slot], sends: &mut Vec<Act>) {
    let mut grid: Vec<Domain> = Vec::new();
    for slot in run {
        match slot.id.as_str() {
            "status" => {
                flush(ui, theme, state, view, layout, &mut grid, sends);
                status_band(ui, theme, state, view, layout);
            }
            "needs" => {
                flush(ui, theme, state, view, layout, &mut grid, sends);
                needs(ui, theme, state, view, layout);
            }
            "crops" => {
                flush(ui, theme, state, view, layout, &mut grid, sends);
                full_card(ui, theme, Domain::Crops.id(), Some(Domain::Crops.tint()), |ui| card(ui, theme, state, view, layout, Domain::Crops, sends));
            }
            id => {
                if let Some(d) = Domain::from_id(id).filter(|d| present(*d, view, state)) {
                    grid.push(d);
                }
            }
        }
    }
    flush(ui, theme, state, view, layout, &mut grid, sends);
}

/// Your things: what the home keeps, the inventory's own sections (pages/inventory.rs `section`) in
/// the order the layout's `things` lists them, side by side as many as fit at the layout's card
/// width (a 2560-point screen shows all four, a 1280 window two), each section's frame its own
/// tint. Under a heading with the widget's picture and name, which says in a hint what it holds.
/// Each section is a jump's target as "things/" and its id (`GuiState::go_your_home_at`).
fn things(ui: &mut Ui, theme: &Theme, state: &mut GuiState, layout: &Layout, acts: &mut inventory::Acts) {
    let ids: Vec<&str> = layout.things.iter().map(String::as_str).collect();
    if ids.is_empty() {
        return;
    }
    let top = ui.cursor().min;
    widgets::with_hint(ui, "your_home.things_hint", |ui| {
        ui.horizontal(|ui| {
            let icon = layout.icon("things");
            if !icon.is_empty() {
                let size = theme.font_size_heading * 1.3;
                let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
                widgets::emoji::text(ui.painter(), r.center(), Align2::CENTER_CENTER, icon, FontId::proportional(size * 0.86), theme.text_primary());
            }
            ui.add(egui::Label::new(RichText::new(layout::name("things")).size(theme.font_size_heading).strong().color(theme.text_primary())).selectable(false));
        })
    });
    ui.add_space(theme.spacing_xs);
    let trees = inventory::Trees { force: None, default_open: !state.homes.trees_start_collapsed };
    let gap = theme.spacing_md;
    let across = cards::columns_for(ui.available_width().max(1.0), layout.card_width, gap, ids.len()).clamp(1, ids.len());
    ui.columns(across, |cols| {
        for (i, id) in ids.iter().enumerate() {
            let ui = &mut cols[i % across];
            let r = ui.scope(|ui| inventory::section(ui, theme, state, id, trees, acts)).response.rect;
            // "things/" and its id, apart from the dashboard's own Storage widget ("storage").
            mark_target(ui, theme, &format!("things/{id}"), r);
        }
    });
    mark_target(ui, theme, "things", Rect::from_min_max(top, egui::pos2(top.x + ui.available_width(), ui.cursor().min.y)));
    ui.add_space(theme.spacing_md);
}

/// TAKE ME HOME (the operator, 2026-12-29: "I can't find my way to the home easily."): one press, and the Map's guide leads you through
/// the world to your front door (maps/search.rs `guide_me`), by lift and tram where that is the way. On this page and on the Game page. Not
/// drawn for a guest, who has no home there, nor while you are in no world.
pub(crate) fn take_me_home(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let Some(id) = state.build.ship_structure.as_ref().filter(|_| state.world.world_entered).and_then(|s| s.home_plot()).map(|p| format!("home:{}", p.id)) else { return };
    if state.world.guide.as_ref().is_some_and(|g| matches!(&g.to, GuideTo::Find(f) if f.id == id)) {
        if widgets::Button::secondary(t("talk.guide_clear")).hint("talk.guide_clear_hint").show(ui, theme) {
            state.world.guide = None;
        }
    } else if widgets::Button::primary(t("your_home.take_me")).hint("your_home.take_me_hint").show(ui, theme) {
        if let Some(home) = search::own_home(state) {
            search::guide_me(state, &home);
        }
    }
}

/// Under this width, points, the title's row goes on to a second line.
const TITLE_ROW_W: f32 = 480.0;

/// The page's title and Take me home, with the Arrange button at its right. Returns whether the Arrange panel is open.
fn title_row(ui: &mut Ui, theme: &Theme, state: &mut GuiState) -> bool {
    let id = egui::Id::unique("your_home_arranging");
    let mut open = ui.data(|m| m.get_temp::<bool>(id)).unwrap_or(false);
    let mut arrange = |ui: &mut Ui| {
        let words = if open { t("your_home.arrange_done") } else { t("your_home.arrange") };
        if widgets::Button::secondary(words).hint("your_home.arrange_hint").show(ui, theme) {
            open = !open;
            ui.data_mut(|m| m.insert_temp(id, open));
        }
    };
    // Where the three do not fit beside each other, on to a second line: Arrange lay over Take me home (2027-01-01).
    if ui.available_width() < TITLE_ROW_W {
        ui.horizontal_wrapped(|ui| {
            widgets::section_header(ui, theme, t("your_home.title"));
            take_me_home(ui, theme, state);
            arrange(ui);
        });
    } else {
        ui.horizontal(|ui| {
            widgets::section_header(ui, theme, t("your_home.title"));
            take_me_home(ui, theme, state);
            ui.with_layout(Lay::right_to_left(Align::Center), |ui| arrange(ui));
        });
    }
    open
}

/// The Arrange panel: show, hide and move the widgets; each change is written to the layout file
/// at once, and a write that fails says why.
fn arrange_panel(ui: &mut Ui, theme: &Theme, layout: &Layout) {
    let err_id = egui::Id::unique("your_home_arrange_error");
    full_card(ui, theme, "arrange", None, |ui| {
        ui.add(egui::Label::new(RichText::new(t("your_home.arrange_title")).size(theme.font_size_heading).strong().color(theme.text_primary())).selectable(false));
        if let Some(next) = layout::arrange(ui, theme, layout) {
            let result = layout::save(&humanity_core::storage::data_dir(), &next);
            ui.data_mut(|m| match result {
                Ok(()) => {
                    m.remove::<String>(err_id);
                }
                Err(e) => {
                    m.insert_temp(err_id, e);
                }
            });
        }
        if let Some(e) = ui.data(|m| m.get_temp::<String>(err_id)) {
            widgets::alert(ui, theme, widgets::AlertKind::Error, &tf("your_home.arrange_failed", &[("why", &e)]));
        }
    });
}

/// Draw the gathered grid widgets as cards in columns that fill the width (as many as fit at the
/// layout's `card_width`), each card right under the one above it in its column, so a short card
/// beside a tall one (the animals) leaves no hole under it; then empty the list. A card goes to the
/// column that is shortest so far, so the layout's order reads across the top first.
fn flush(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, layout: &Layout, grid: &mut Vec<Domain>, sends: &mut Vec<Act>) {
    if grid.is_empty() {
        return;
    }
    let list = std::mem::take(grid);
    let gap = theme.spacing_md;
    let width = ui.available_width().max(1.0);
    let cols = cards::columns_for(width, layout.card_width, gap, 8).min(list.len()).max(1);
    let col_w = ((width - gap * (cols as f32 - 1.0)) / cols as f32).floor().max(1.0);
    // reuse: not a reuse: the height each card had on the last frame, egui's layout memory (the way
    // its own Grid keeps its column widths), used only to choose a card's column. Every card is
    // drawn in full every frame; a card's height depends on the column width alone, so the columns
    // settle on the second frame.
    let heights_id = egui::Id::unique(("your_home_card_heights", list[0].id()));
    let mut heights: HashMap<String, f32> = ui.data(|m| m.get_temp(heights_id)).unwrap_or_default();
    let mut tall = vec![0.0_f32; cols];
    let mut columns: Vec<Vec<Domain>> = vec![Vec::new(); cols];
    for d in &list {
        let c = (0..cols).min_by(|a, b| tall[*a].total_cmp(&tall[*b])).unwrap_or(0);
        tall[c] += heights.get(d.id()).copied().unwrap_or(300.0) + gap;
        columns[c].push(*d);
    }
    let top = ui.cursor().min;
    let mut bottom = top.y;
    let mut moved = false;
    for (c, column) in columns.iter().enumerate() {
        let x = top.x + c as f32 * (col_w + gap);
        let mut y = top.y;
        for d in column {
            // Each card in a region of its own, the column's width: a card whose words run wide
            // (a defect the phone test names) cannot widen the cards under it.
            let room = Rect::from_min_max(egui::pos2(x, y), egui::pos2(x + col_w, f32::INFINITY));
            let mut cell = ui.new_child(UiBuilder::new().id_salt(("your_home_card", d.id())).max_rect(room).layout(Lay::top_down(Align::Min)));
            let r = framed(&mut cell, theme, Some(d.tint()), |ui| card(ui, theme, state, view, layout, *d, sends));
            mark_target(ui, theme, d.id(), r);
            if heights.get(d.id()).is_none_or(|h| (h - r.height()).abs() > 0.5) {
                heights.insert(d.id().to_string(), r.height());
                moved = true;
            }
            y = r.max.y + gap;
        }
        bottom = bottom.max(y - gap);
    }
    ui.advance_cursor_after_rect(Rect::from_min_max(top, egui::pos2(top.x + width, bottom)));
    ui.data_mut(|m| m.insert_temp(heights_id, heights));
    if moved {
        ui.ctx().request_repaint();
    }
    ui.add_space(theme.spacing_md);
}

/// A card's corners.
fn corners(theme: &Theme) -> egui::CornerRadius {
    egui::CornerRadius::same(theme.border_radius.round().clamp(0.0, 255.0) as u8)
}

/// A widget the whole width, in a card of its own, in `tint` when it has one; the page can jump to
/// it by `id`.
fn full_card(ui: &mut Ui, theme: &Theme, id: &str, tint: Option<Tint>, body: impl FnOnce(&mut Ui)) {
    let r = framed(ui, theme, tint, body);
    mark_target(ui, theme, id, r);
    ui.add_space(theme.spacing_md);
}

/// What `body` draws in a card the width available, in `tint` when it has one. Returns the card.
fn framed(ui: &mut Ui, theme: &Theme, tint: Option<Tint>, body: impl FnOnce(&mut Ui)) -> Rect {
    let (fill, edge) = match tint {
        Some(t) => {
            let c = tint_section::color(theme, t);
            (c.gamma_multiply(tint_section::SHADE), c)
        }
        None => (theme.bg_card(), theme.border()),
    };
    egui::Frame::NONE
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, edge))
        .corner_radius(corners(theme))
        .inner_margin(egui::Margin::same(theme.card_padding.round().clamp(0.0, 127.0) as i8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            body(ui);
        })
        .response
        .rect
}

/// A widget's heading and body.
fn card(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, layout: &Layout, d: Domain, sends: &mut Vec<Act>) {
    let (s, words) = standing(d, view, state);
    heading(ui, theme, layout.icon(d.id()), d.title(), &words, s);
    ui.add_space(theme.spacing_xs);
    match d {
        Domain::Crops => garden::draw(ui, theme, state, view, layout),
        // The heading already says how many animals and how many need care (`standing`), so the
        // rows come without those two counts (BUG-428: "7 animals" twice).
        Domain::Animals => {
            super::herd::draw_rows_under_counts(ui, theme, &view.herd);
            ui.scope(|ui| hands(ui, theme, "your_home.hands_animals")).response.hint("home.animals_intro");
        }
        Domain::Water => systems::water(ui, theme, state, view, layout),
        Domain::Power => systems::power(ui, theme, state, view, layout),
        Domain::Air => systems::air(ui, theme, state, view, layout),
        Domain::Storage => systems::storage(ui, theme, view),
        Domain::Machines => machines::machines(ui, theme, state, view, sends),
        Domain::Drone => machines::drone(ui, theme, view, sends),
        Domain::Loops => {
            // Whose machines these figures count (2026-11-21): the household's own, the ship's apart.
            if let Some(home) = &state.homes.home_machines {
                super::home_whose::draw(ui, theme, &super::home_whose::whose(home, super::homes::meter_basis(state)));
            }
            let figs = super::homes::loop_figures(state);
            super::home_loops::draw_home_loops(ui, theme, &state.homes.homestead_loops, &figs.metered, figs.grown_kcal, figs.power_meter);
        }
    }
}

/// A widget's heading: its picture and name, and under them its state in words in its colour.
fn heading(ui: &mut Ui, theme: &Theme, icon: &str, title: &str, words: &str, s: Standing) {
    ui.horizontal(|ui| {
        if !icon.is_empty() {
            let size = theme.font_size_heading * 1.3;
            let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
            widgets::emoji::text(ui.painter(), r.center(), Align2::CENTER_CENTER, icon, FontId::proportional(size * 0.86), theme.text_primary());
        }
        ui.add(egui::Label::new(RichText::new(title).size(theme.font_size_heading).strong().color(theme.text_primary())).selectable(false));
    });
    if !words.is_empty() {
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_body).color(colour(theme, s))).wrap());
    }
}

// ── Going to a widget ───────────────────────────────────────────────────────────────────────

/// Ask the page to go to widget (or crops group) `to`, as a click on the status band or a need's line does.
fn jump_to(ctx: &egui::Context, to: &str) {
    widgets::jump::to(ctx, JUMP, to);
}

/// Called with the rect of widget `id` just drawn, so the page can go to it.
fn mark_target(ui: &Ui, theme: &Theme, id: &str, rect: Rect) {
    widgets::jump::mark(ui, theme, JUMP, id, rect);
}

/// Does the home have anything of `d` to show? Crops, air and storage always (each says when it
/// is empty); the rest only when the home has them (a Cabin has no animals and no tanks).
pub fn present(d: Domain, view: &HomeView, state: &GuiState) -> bool {
    match d {
        Domain::Crops | Domain::Air | Domain::Storage => true,
        Domain::Animals => !view.herd.is_empty(),
        Domain::Water => {
            let w = &view.water;
            w.capacity_l > 0.0 || !w.tanks.is_empty() || !w.makers.is_empty() || !w.treats.is_empty() || !w.from_air.is_empty() || w.using_lpm > 0.0
        }
        Domain::Power => {
            let p = &view.power;
            !p.generators.is_empty() || !p.batteries.is_empty() || p.ship.is_some() || p.using_w > 0.0 || p.making_w > 0.0
        }
        Domain::Machines => !view.machines.is_empty() || !view.switches.is_empty(),
        Domain::Drone => view.drone.is_some(),
        Domain::Loops => super::homes::home_has_loops(state) && !state.homes.homestead_loops.is_empty(),
    }
}

// ── The top line, the status band and the hand jobs ─────────────────────────────────────────

/// How the whole home stands: the worst of its parts.
pub fn overall(view: &HomeView, state: &GuiState) -> Standing {
    let mut worst = Domain::ALL.into_iter().filter(|d| present(*d, view, state)).map(|d| standing(d, view, state).0).max().unwrap_or(Standing::Good);
    if !view.needs.is_empty() {
        worst = worst.max(Standing::Watch);
    }
    worst
}

fn top_line(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView) {
    let s = overall(view, state);
    let words = match s {
        Standing::Good => t("your_home.all_well"),
        Standing::Watch => t("your_home.some_watch"),
        Standing::Act => t("your_home.some_act"),
    };
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_heading).strong().color(colour(theme, s))).wrap());
    let rules = match view.rules {
        Rules::Full => t("your_home.running"),
        Rules::Away => t("your_home.away"),
        Rules::Held => t("your_home.held"),
    };
    ui.add(egui::Label::new(RichText::new(tf("common.two_sentences", &[("first", &t("your_home.source_here")), ("second", &rules)])).size(theme.font_size_small).color(theme.text_muted())).wrap());
}

/// The status band: a tile for each part of the home the layout shows, in its order; a click goes
/// to that part's widget. True when a tile was clicked.
fn status_band(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, layout: &Layout) -> bool {
    let shown: Vec<Domain> = layout.widgets.iter().filter(|s| s.show).filter_map(|s| Domain::from_id(&s.id)).filter(|d| present(*d, view, state)).collect();
    if shown.is_empty() {
        return false;
    }
    let mut asked = false;
    let gap = theme.spacing_sm;
    // Two across at least on a narrow window, so the band stays a glance.
    let min_w = layout.stat_width.min(((ui.available_width() - gap) / 2.0).floor()).max(120.0);
    // One height for every tile: its name's row, its figure's, two rows of words (a tile cuts its
    // words to two rows, the rest on hover), the spacing between them and its padding.
    let row = |size: f32| ui.ctx().fonts_mut(|f| f.row_height(&FontId::proportional(size)));
    let tile_h = (theme.font_size_heading * 1.5).max(row(theme.font_size_heading)) + row(theme.font_size_title) + 2.0 * row(theme.font_size_body) + 2.0 * ui.spacing().item_spacing.y + 2.0 * theme.card_padding + 3.0;
    cards::Grid::new("your_home_status").min_width(min_w).plain().gap(gap).max_columns(shown.len()).show(ui, theme, shown.len(), |ui, i| {
        let d = shown[i];
        let (s, _) = standing(d, view, state);
        let stat = Stat { icon: layout.icon(d.id()), name: d.title(), headline: headline(d, view, state), words: tile_words(d, view, state), colour: colour(theme, s) };
        if stat_tile::show(ui, theme, ("your_home_stat", d.id()), &stat, ui.available_width(), tile_h, "your_home.stat_hint") {
            jump_to(ui.ctx(), d.id());
            asked = true;
        }
    });
    ui.add_space(theme.spacing_md);
    asked
}

/// A part's one figure on the status band.
fn headline(d: Domain, view: &HomeView, state: &GuiState) -> String {
    match d {
        Domain::Crops => garden::headline(state, view),
        Domain::Animals => tn("home.animals_count", view.herd.iter().filter(|r| !r.dead).count() as i64, &[]),
        Domain::Water => {
            let w = &view.water;
            if w.capacity_l > 0.0 {
                tf("your_home.stat_full", &[("n", &format!("{:.0}", (w.stored_l / w.capacity_l * 100.0).clamp(0.0, 100.0)))])
            } else {
                tf("home_systems.lpm", &[("n", &lpm_text(w.making_lpm))])
            }
        }
        Domain::Power => match battery_pct(view) {
            Some(pct) => tf("your_home.stat_charged", &[("n", &format!("{pct:.0}"))]),
            // What the home's own generators make (never the ship's feed, since 2026-12-19): watts
            // up to ten thousand, then kilowatts ("12.4 kW", not "12400 W").
            None if view.power.making_w >= 10_000.0 => tf("your_home.stat_kw", &[("n", &format!("{:.1}", view.power.making_w / 1000.0))]),
            None => tf("home_systems.watts", &[("n", &format!("{:.0}", view.power.making_w))]),
        },
        Domain::Air => {
            if view.air.known {
                tf("your_home.stat_oxygen", &[("n", &format!("{:.1}", view.air.o2_pct))])
            } else {
                t("your_home.stat_ship_air").to_string()
            }
        }
        Domain::Storage => tn("your_home.stat_things", i64::from(view.storage.items), &[]),
        Domain::Machines => {
            let n: usize = view.machines.iter().map(|m| m.ids.len()).sum();
            if n > 0 {
                tn("your_home.stat_machines", n as i64, &[])
            } else {
                tn("your_home.stat_switches", view.switches.iter().map(|f| i64::from(f.count)).sum(), &[])
            }
        }
        Domain::Drone => view.drone.as_ref().map(|d| machines::phase_word(&d.phase).to_string()).unwrap_or_default(),
        Domain::Loops => {
            let figs = super::homes::loop_figures(state);
            let closed = state.homes.homestead_loops.iter().filter(|l| l.closes_given(figs.grown_kcal)).count();
            tf("your_home.stat_loops", &[("closed", &closed), ("total", &state.homes.homestead_loops.len())])
        }
    }
}

/// A part's words on its status tile: how it stands, without the figure the tile's headline already
/// says (the heading's words would say "7 animals" under "7 animals").
fn tile_words(d: Domain, view: &HomeView, state: &GuiState) -> String {
    match d {
        Domain::Animals => {
            let care = view.herd.iter().filter(|r| r.alert && !r.dead).count() as i64;
            if care > 0 { tn("home.animals_need_care", care, &[]) } else { t("your_home.stat_cared").to_string() }
        }
        Domain::Power => t(power_state(view).1).to_string(),
        Domain::Storage => {
            if view.storage.items == 0 { t("your_home.storage_empty").to_string() } else { tn("your_home.stat_kinds", i64::from(view.storage.kinds), &[]) }
        }
        // What needs looking at, without the areas count (the headline counts the plants).
        Domain::Crops => {
            let (_, areas, parts) = crops_parts(state, view);
            if parts.is_empty() { areas.unwrap_or_default() } else { parts.join(t("common.clause_separator")) }
        }
        Domain::Loops => {
            let figs = super::homes::loop_figures(state);
            let all = state.homes.homestead_loops.iter().all(|l| l.closes_given(figs.grown_kcal));
            t(if all { "your_home.stat_loops_all" } else { "your_home.stat_loops_open" }).to_string()
        }
        _ => standing(d, view, state).1,
    }
}

/// How the power stands and its words' key: making enough, the ship covering the rest, on the
/// battery, or the battery low.
fn power_state(view: &HomeView) -> (Standing, &'static str) {
    let p = &view.power;
    if p.balance_w >= 0.0 {
        (Standing::Good, "home_systems.power_ok")
    } else if p.ship.is_some() {
        (Standing::Good, "home_systems.power_ship")
    } else if battery_pct(view).is_none_or(|v| v > BATTERY_LOW_PCT) {
        (Standing::Watch, "home_systems.power_battery")
    } else {
        (Standing::Act, "home_systems.power_low")
    }
}

/// One line of Needs you: its words and where a click on it goes.
#[derive(Debug, Clone, PartialEq)]
pub struct NeedLine {
    pub words: String,
    pub to: String,
}

/// The hand jobs as lines, like jobs on like machines together: "Aeroponic tower (16): 160 crops
/// ripe to harvest" for sixteen towers, the machine's own name for one. Crops in machines the home
/// no longer has are left out: no hand can reach them (the crops widget says so).
pub fn need_lines(state: &GuiState, view: &HomeView) -> Vec<NeedLine> {
    let titles = garden::titles(state, view);
    // (job, the area's group, a pest's name) -> (areas, count, the first area's name)
    let mut groups: Vec<((u8, String, String), u32, u32, String)> = Vec::new();
    let mut rest: Vec<NeedLine> = Vec::new();
    for n in &view.needs {
        let (job, area, count, pest) = match n {
            Need::Harvest { area, count } => (0u8, area, *count, String::new()),
            Need::Water { area, count } => (1, area, *count, String::new()),
            Need::Pest { area, name, .. } => (2, area, 1, name.clone()),
            Need::Collect { .. } | Need::AnimalCare { .. } => {
                rest.push(NeedLine { words: need_words(n, &titles, state), to: Domain::Animals.id().into() });
                continue;
            }
            Need::Refuel { .. } => {
                rest.push(NeedLine { words: need_words(n, &titles, state), to: Domain::Power.id().into() });
                continue;
            }
        };
        if garden::is_older(state, view, area) {
            continue;
        }
        let key = (job, garden::group_key(state, view, area), pest);
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => {
                g.1 += 1;
                g.2 += count;
            }
            None => groups.push((key, 1, count, titles.get(area).cloned().unwrap_or_default())),
        }
    }
    let kinds: HashMap<String, String> = garden::groups(state, view).into_iter().map(|g| (format!("crops:{}", g.kind.key()), g.title)).collect();
    let mut out: Vec<NeedLine> = groups
        .into_iter()
        .map(|((job, to, pest), areas, count, first)| {
            let kind = kinds.get(&to).cloned().unwrap_or_default();
            let place = if areas == 1 { first } else { tn("your_home.counted", i64::from(areas), &[("machine", &kind)]) };
            let words = match job {
                0 => tn("your_home.need_harvest", i64::from(count), &[("area", &place)]),
                1 => tn("your_home.need_water", i64::from(count), &[("area", &place)]),
                _ => tf("your_home.need_pest", &[("area", &place), ("pest", &pest)]),
            };
            NeedLine { words, to }
        })
        .collect();
    out.extend(rest);
    out
}

/// "Needs you in the world": the hand jobs, each a line that goes to its widget on a click. True
/// when a line was clicked.
fn needs(ui: &mut Ui, theme: &Theme, state: &GuiState, view: &HomeView, layout: &Layout) -> bool {
    let lines = need_lines(state, view);
    let mut asked = false;
    full_card(ui, theme, "needs", Some(Tint::Red), |ui| {
        let (s, words) = if lines.is_empty() { (Standing::Good, t("your_home.needs_none").to_string()) } else { (Standing::Watch, tn("your_home.needs_lines", lines.len() as i64, &[])) };
        heading(ui, theme, layout.icon("needs"), t("your_home.needs"), &words, s);
        if lines.is_empty() {
            return;
        }
        widgets::glossary_note(ui, theme, "your_home.needs_intro");
        ui.add_space(theme.spacing_xs);
        let least = widgets::touch::min(ui).y;
        for (i, l) in lines.iter().enumerate() {
            let row = ui.scope_builder(UiBuilder::new().id_salt(("your_home_need", i)).sense(Sense::click()), |ui| {
                ui.set_min_height(least);
                ui.set_min_width(ui.available_width());
                ui.style_mut().interaction.selectable_labels = false;
                ui.horizontal(|ui| {
                    ui.set_min_height(least);
                    ui.add(egui::Label::new(RichText::new(&l.words).size(theme.font_size_body).color(theme.text_primary())).wrap());
                });
            });
            let resp = row.response.hint("your_home.need_hint");
            if resp.hovered() {
                ui.painter().rect_filled(resp.rect, corners(theme), theme.hover_over(theme.bg_card()).gamma_multiply(0.5));
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                jump_to(ui.ctx(), &l.to);
                asked = true;
            }
        }
    });
    asked
}

/// One hand job in words, its area named as the page names it (`garden::titles`).
pub fn need_words(n: &Need, titles: &HashMap<String, String>, state: &GuiState) -> String {
    let area = |a: &str| titles.get(a).cloned().unwrap_or_else(|| a.to_string());
    match n {
        Need::Harvest { area: a, count } => tn("your_home.need_harvest", i64::from(*count), &[("area", &area(a))]),
        Need::Water { area: a, count } => tn("your_home.need_water", i64::from(*count), &[("area", &area(a))]),
        Need::Pest { area: a, name, .. } => tf("your_home.need_pest", &[("area", &area(a)), ("pest", name)]),
        Need::Collect { kind, count } => tn("your_home.need_collect", i64::from(*count), &[("kind", kind)]),
        Need::AnimalCare { count } => tn("your_home.need_care", i64::from(*count), &[]),
        Need::Refuel { machine, count } => tn("your_home.need_refuel", i64::from(*count), &[("machine", &machine_name(state, machine))]),
    }
}

// ── How each part stands ────────────────────────────────────────────────────────────────────

/// A part's state in words, and how it stands.
pub fn standing(d: Domain, view: &HomeView, state: &GuiState) -> (Standing, String) {
    match d {
        Domain::Crops => crops_standing(state, view),
        Domain::Animals => {
            let alive = view.herd.iter().filter(|r| !r.dead).count() as i64;
            let care = view.herd.iter().filter(|r| r.alert && !r.dead).count() as i64;
            let mut parts = vec![tn("home.animals_count", alive, &[])];
            if care > 0 {
                parts.push(tn("home.animals_need_care", care, &[]));
            }
            (if care > 0 { Standing::Watch } else { Standing::Good }, parts.join(t("common.clause_separator")))
        }
        Domain::Water => {
            let w = &view.water;
            let (s, key) = if w.making_lpm >= w.using_lpm {
                (Standing::Good, "home_systems.water_ok")
            } else if w.days_left >= WATER_SHORT_DAYS {
                (Standing::Watch, "home_systems.water_store")
            } else {
                (Standing::Act, "home_systems.water_short")
            };
            let mut parts = vec![t(key).to_string()];
            if w.capacity_l > 0.0 && w.using_lpm > 0.0 {
                parts.push(tf("your_home.days_stored", &[("n", &format!("{:.1}", w.days_left))]));
            }
            (s, parts.join(t("common.clause_separator")))
        }
        Domain::Power => {
            let (s, key) = power_state(view);
            let mut parts = vec![t(key).to_string()];
            if let Some(v) = battery_pct(view) {
                parts.push(tf("your_home.battery_pct", &[("pct", &format!("{v:.0}"))]));
            }
            (s, parts.join(t("common.clause_separator")))
        }
        Domain::Air => {
            let a = &view.air;
            if !a.known {
                (Standing::Good, t("your_home.air_ship").to_string())
            } else if a.breathable {
                (Standing::Good, t("home_systems.air_ok").to_string())
            } else {
                (Standing::Act, t("home_systems.air_bad").to_string())
            }
        }
        Domain::Storage => {
            let st = &view.storage;
            if st.items == 0 {
                (Standing::Good, t("your_home.storage_empty").to_string())
            } else {
                (Standing::Good, tf("your_home.storage_words", &[("items", &st.items), ("kinds", &st.kinds)]))
            }
        }
        Domain::Machines => machines_standing(view),
        Domain::Drone => {
            let held = view.drone.as_ref().is_some_and(|d| d.held_launch.is_some());
            (if held { Standing::Watch } else { Standing::Good }, machines::drone_words(view))
        }
        Domain::Loops => {
            let figs = super::homes::loop_figures(state);
            let closed = state.homes.homestead_loops.iter().filter(|l| l.closes_given(figs.grown_kcal)).count();
            let total = state.homes.homestead_loops.len();
            let s = if closed == total { Standing::Good } else { Standing::Watch };
            (s, tf("home.loops_summary", &[("closed", &closed), ("total", &total)]))
        }
    }
}

/// How the crops stand: the home's grow areas, leaving out crops in machines the home no longer has
/// (no hand reaches them; the crops widget sums them in a line of their own).
fn crops_standing(state: &GuiState, view: &HomeView) -> (Standing, String) {
    let (s, areas, parts) = crops_parts(state, view);
    (s, areas.into_iter().chain(parts).collect::<Vec<_>>().join(t("common.clause_separator")))
}

/// The crops' state in parts: how it stands, the grow areas planted (None when there are none) and
/// the rest (ripe, short of water, dead; or that nothing is planted).
fn crops_parts(state: &GuiState, view: &HomeView) -> (Standing, Option<String>, Vec<String>) {
    let reach: Vec<&GrowArea> = view.crops.iter().filter(|a| !garden::is_older_area(state, a)).collect();
    let areas = reach.iter().filter(|a| a.crops > 0).count() as i64;
    let dead: u32 = reach.iter().map(|a| a.dead).sum();
    if areas == 0 {
        return if dead > 0 { (Standing::Watch, None, vec![tn("your_home.crops_dead", i64::from(dead), &[])]) } else { (Standing::Good, None, vec![t("your_home.crops_none").to_string()]) };
    }
    let ripe: u32 = reach.iter().map(|a| a.ripe).sum();
    let thirsty: u32 = reach.iter().map(|a| a.thirsty).sum();
    let mut parts = Vec::new();
    if ripe > 0 {
        parts.push(tn("your_home.crops_ripe", i64::from(ripe), &[]));
    }
    if thirsty > 0 {
        parts.push(tn("your_home.crops_thirsty", i64::from(thirsty), &[]));
    }
    if dead > 0 {
        parts.push(tn("your_home.crops_dead", i64::from(dead), &[]));
    }
    let s = if thirsty > 0 || dead > 0 { Standing::Watch } else { Standing::Good };
    (s, Some(tn("your_home.crops_areas", areas, &[])), parts)
}

fn machines_standing(view: &HomeView) -> (Standing, String) {
    let (mut working, mut waiting, mut resting, mut stopped, mut off) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for m in &view.machines {
        let n = m.ids.len();
        match &m.state {
            Some(AutoState::Working { .. }) | Some(AutoState::Starting) => working += n,
            Some(AutoState::Waiting { .. }) => waiting += n,
            // Enough on hand, or a printer with nothing on its list: neither is a fault.
            Some(AutoState::Resting { .. } | AutoState::NothingListed) => resting += n,
            // Switched off by its owner (rung 2): their choice, not a fault.
            Some(AutoState::SwitchedOff) => off += n,
            Some(_) => stopped += n,
            None => {}
        }
    }
    let mut parts = Vec::new();
    for (n, key) in [
        (working, "your_home.machines_working"),
        (waiting, "your_home.machines_waiting"),
        (resting, "your_home.machines_resting"),
        (off, "your_home.machines_off"),
        (stopped, "your_home.machines_stopped"),
    ] {
        if n > 0 {
            parts.push(tn(key, n as i64, &[]));
        }
    }
    if parts.is_empty() && !view.machines.is_empty() {
        parts.push(t("your_home.machines_unreported").to_string());
    }
    // A home with switches and no automated machine: how many are on, and where to set them.
    if parts.is_empty() {
        let on: u32 = view.switches.iter().filter_map(|f| f.on).sum();
        if !view.switches.is_empty() {
            parts.push(tf("your_home.switches_on", &[("n", &on)]));
        }
    }
    let s = if waiting > 0 || stopped > 0 { Standing::Watch } else { Standing::Good };
    (s, parts.join(t("common.clause_separator")))
}

/// The battery's charge in percent, None with no battery.
fn battery_pct(view: &HomeView) -> Option<f32> {
    let p = &view.power;
    (p.battery_capacity_wh > 0.0).then(|| (p.battery_wh / p.battery_capacity_wh * 100.0).clamp(0.0, 100.0))
}

// ── Lines shared by the widgets ─────────────────────────────────────────────────────────────

/// A grow area's lines: what grows there, ripe and when the next is, its health and water, its
/// pests. Each with how it stands, where that matters (None: plain).
pub fn area_lines(a: &GrowArea, view: &HomeView) -> Vec<(String, Option<Standing>)> {
    let mut out = Vec::new();
    if a.crops > 0 {
        let name = view.plant_names.get(&a.plant).cloned().unwrap_or_else(|| a.plant.clone());
        let mut grows = tn("your_home.area_plants", i64::from(a.crops), &[("plant", &name)]);
        if a.others > 0 {
            grows = format!("{grows} {}", tn("your_home.area_others", i64::from(a.others), &[]));
        }
        out.push((grows, None));
        let mut ripe = Vec::new();
        if a.ripe > 0 {
            ripe.push(tn("your_home.crops_ripe", i64::from(a.ripe), &[]));
        }
        if let Some(at) = a.next_ripe_at {
            ripe.push(tf("your_home.area_next", &[("when", &when(at, view))]));
        }
        if !ripe.is_empty() {
            out.push((ripe.join(t("common.clause_separator")), (a.ripe > 0).then_some(Standing::Good)));
        }
        let water = if a.by_hand { t("your_home.area_hand") } else { t("your_home.area_irrigated") };
        let health = tf("your_home.area_health", &[("health", &a.health), ("water", &a.water)]);
        out.push((humanity_core::i18n::clauses(&[&health, water]), None));
    }
    if a.thirsty > 0 {
        out.push((tn("your_home.crops_thirsty", i64::from(a.thirsty), &[]), Some(Standing::Watch)));
    }
    if a.dead > 0 {
        out.push((tn("your_home.crops_dead", i64::from(a.dead), &[]), Some(Standing::Watch)));
    }
    for p in &a.pests {
        out.push((tf("your_home.area_pest", &[("pest", &p.name), ("pct", &format!("{:.0}", p.level * 100.0))]), Some(Standing::Watch)));
    }
    if a.outdoors {
        out.push((t("your_home.area_outdoors").to_string(), None));
    }
    out
}

/// Label and value rows, as the Ship status page draws them.
fn rows(ui: &mut Ui, theme: &Theme, salt: &str, rows: &[(&str, String)]) {
    egui::Grid::new(("your_home_rows", salt)).num_columns(2).spacing([theme.spacing_md, theme.spacing_xs]).show(ui, |ui| {
        for (label, value) in rows {
            // Names and values may carry glossary marks (the ship's reactor; kWh, atm), so a marked term
            // reads as its word and opens its card (a plain label showed the marks themselves).
            widgets::glossary_line(ui, theme, label, theme.font_size_body, theme.text_secondary());
            widgets::glossary_line(ui, theme, value, theme.font_size_body, theme.text_primary());
            ui.end_row();
        }
    });
}

/// The Water widget's lines under its tank (BUG-428): each tank fold and what flows into it from
/// outside, the machines that bring water in, those that draw water and send it on changed (a
/// heater), and the air handlers' coils as water given back from the air, saying so when a coil
/// condenses nothing.
pub(crate) fn water_lines(state: &GuiState, w: &humanity_systems::home_view::Water) -> Vec<String> {
    // "Tank: 120 of 1000 L", the way the language writes a label and what it says.
    let said_of = |name: &str, words: &str| tf("common.label_value", &[("label", &name), ("value", &words)]);
    let mut out = Vec::new();
    for f in &w.tanks {
        let mut words = tf("home_systems.litres_of", &[("n", &format!("{:.0}", f.litres)), ("cap", &format!("{:.0}", f.capacity_l))]);
        if f.inflow_lpm > 0.0 {
            let what = water_inlet_name(state, &f.machine).unwrap_or_else(|| t("your_home.inflow_unnamed").to_string());
            words = humanity_core::i18n::clauses(&[&words, &tf("your_home.tank_inflow", &[("what", &what), ("n", &lpm_text(f.inflow_lpm))])]);
        }
        out.push(said_of(&counted(state, &f.machine, f.count), &words));
    }
    // A rate is shown only for what runs, and never as a zero for something flowing: none
    // running says so with no rate, running with nothing flowing says that in words.
    for f in &w.makers {
        let words = tf("your_home.running_of", &[("running", &f.running), ("n", &f.count)]);
        let rate = match (f.running, f.lpm > 0.0) {
            (0, _) => String::new(),
            (_, false) => t("your_home.none_flowing").to_string(),
            (_, true) => tf("home_systems.lpm", &[("n", &lpm_text(f.lpm))]),
        };
        out.push(said_of(&machine_name(state, &f.machine), &humanity_core::i18n::clauses(&[&words, &rate])));
    }
    for f in &w.treats {
        let words = if f.running > 0 && f.lpm > 0.0 {
            let lpm = lpm_text(f.lpm);
            let args: [(&str, &dyn std::fmt::Display); 3] = [("running", &f.running), ("n", &f.count), ("lpm", &lpm)];
            tf("your_home.treats", &args)
        } else {
            let running = tf("your_home.running_of", &[("running", &f.running), ("n", &f.count)]);
            humanity_core::i18n::clauses(&[&running, if f.running > 0 { t("your_home.none_flowing") } else { "" }])
        };
        out.push(said_of(&machine_name(state, &f.machine), &words));
    }
    for f in &w.from_air {
        let lpm = lpm_text(f.lpm);
        let args: [(&str, &dyn std::fmt::Display); 3] = [("running", &f.running), ("n", &f.count), ("lpm", &lpm)];
        let words = if f.lpm > 0.0 { tf("your_home.from_air", &args) } else { tf("your_home.from_air_none", &args) };
        out.push(said_of(&counted(state, &f.machine, f.count), &words));
    }
    out
}

/// Litres a minute as the Water lines print them: a tenth from 0.05 up, a hundredth under it, so a
/// flow is never printed as "0.0" (the view keeps any flow at 0.01 at least, `home_view::water`).
fn lpm_text(lpm: f32) -> String {
    if lpm >= 0.05 { format!("{lpm:.1}") } else { format!("{lpm:.2}") }
}

/// The name a machine's data gives the water it lets in from outside (a cistern's "rain
/// catchment"): its first water out port that flows. None without the catalog (a view sent to a
/// phone) or a name.
fn water_inlet_name(state: &GuiState, key: &str) -> Option<String> {
    use humanity_core::utilities::{PortDir, Utility};
    let def = state.homes.home_machines.as_ref()?.catalog.get(key)?;
    def.derive_ports()
        .into_iter()
        .find(|p| matches!(p.utility, Utility::Water | Utility::HotWater) && p.dir == PortDir::Out && p.flow_lpm > 0.0)
        .map(|p| p.label)
        .filter(|l| !l.trim().is_empty())
}

/// Where a person would look for a hand job's control, a line saying it needs their character in the
/// world (section 3: hand jobs are never buttons here).
fn hands(ui: &mut Ui, theme: &Theme, key: &'static str) {
    ui.add_space(theme.spacing_xs);
    widgets::glossary_note(ui, theme, key);
}

/// What an automated machine is doing, in words, and how that stands.
pub fn auto_words(m: &AutoMachine) -> (Standing, String) {
    auto_state_words(m.state.as_ref())
}

/// The same from the state alone, for the factory lines among the vehicles; None is a machine the
/// crafting tick has not reported.
pub fn auto_state_words(state: Option<&AutoState>) -> (Standing, String) {
    match state {
        Some(AutoState::Working { pct }) => (Standing::Good, tf("your_home.auto_working", &[("pct", pct)])),
        Some(AutoState::Starting) => (Standing::Good, t("your_home.auto_starting").to_string()),
        Some(AutoState::Waiting { item, name, short, in_drum }) => {
            let key = if *in_drum { "your_home.auto_waiting_drum" } else { "your_home.auto_waiting" };
            (Standing::Watch, tf(key, &[("n", &humanity_core::amount::amount(item, *short)), ("item", name)]))
        }
        Some(AutoState::Resting { item, name, keep }) => (Standing::Good, tf("your_home.auto_resting", &[("n", &humanity_core::amount::amount(item, *keep)), ("item", name)])),
        Some(AutoState::PadFull) => (Standing::Watch, t("your_home.auto_pad_full").to_string()),
        Some(AutoState::InventoryFull) => (Standing::Watch, t("your_home.auto_full").to_string()),
        Some(AutoState::NoHome) => (Standing::Watch, t("your_home.auto_no_home").to_string()),
        Some(AutoState::UnknownRecipe) => (Standing::Act, t("your_home.auto_unknown").to_string()),
        Some(AutoState::SwitchedOff) => (Standing::Good, t("your_home.auto_off").to_string()),
        Some(AutoState::NothingListed) => (Standing::Good, t("your_home.auto_nothing_listed").to_string()),
        Some(AutoState::NoPipe) => (Standing::Act, t("your_home.auto_no_pipe").to_string()),
        None => (Standing::Good, t("your_home.machines_unreported").to_string()),
    }
}

// ── Words from the view's ids ───────────────────────────────────────────────────────────────

/// A wrapping line of text.
fn line(ui: &mut Ui, theme: &Theme, words: &str, c: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_body).color(c)).wrap());
}

/// When a game-time instant comes, from the view's clock, in real time at its speed: "in 3 days",
/// "in 5 hours", "in 20 minutes", "in under a minute". Turned into words here, on the device, so
/// the view carries only the instant (section 4.2).
pub fn when(at: f64, view: &HomeView) -> String {
    let game_s = (at - view.as_of).max(0.0);
    if view.time_speed <= 0.0 {
        return t("your_home.when_held").to_string();
    }
    let s = game_s / f64::from(view.time_speed);
    if s >= 1.5 * 86_400.0 {
        tn("your_home.in_days", (s / 86_400.0).round() as i64, &[])
    } else if s >= 1.5 * 3_600.0 {
        tn("your_home.in_hours", (s / 3_600.0).round() as i64, &[])
    } else if s >= 90.0 {
        tn("your_home.in_minutes", (s / 60.0).round() as i64, &[])
    } else {
        t("your_home.in_moment").to_string()
    }
}

/// A machine type's name from the household's catalog (data/machines/), or its id made readable
/// when the catalog does not have it ("drone_hangar" reads "Drone hangar").
pub fn machine_name(state: &GuiState, key: &str) -> String {
    if let Some(def) = state.homes.home_machines.as_ref().and_then(|h| h.catalog.get(key)) {
        return def.label.clone();
    }
    readable(key)
}

/// A machine's name with how many there are: "Solar panel" for one, "Solar panel (6)" for six.
fn counted(state: &GuiState, key: &str, n: u32) -> String {
    tn("your_home.counted", i64::from(n), &[("machine", &machine_name(state, key))])
}

/// An id made readable: its underscores as spaces, its first letter a capital.
fn readable(id: &str) -> String {
    let words = id.replace('_', " ");
    let mut c = words.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

// pub(crate): the engine's fit test draws the page with its helpers (engine/home_view_tests.rs).
#[cfg(test)]
#[path = "your_home_tests.rs"]
pub(crate) mod tests;
