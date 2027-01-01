//! The Apps page as a list (2026-12-24), its first look: three columns, the operator's words: "Like
//! we want not yet installed apps on the bottom. HumanityOS' apps on top. And then installed apps
//! in the middle. We want it sorted alphabetically. We can do a like table of contents like list on
//! the left half and a details panel on the right side. Could add a third column for specs on the
//! device, like my PC and its connected peripherals and what not."
//!
//! - LEFT, one list under four headings that never leave it (widgets/contents_list.rs), A to Z under
//!   each: HumanityOS's own apps, the game above them all so it is always easy to find; what is on
//!   this computer (games, programs, what the person added, and every other app Windows lists); what is
//!   not installed yet; and websites (the catalog's web apps, Help and Services), which are no apps to
//!   install and so stand apart, last and folded until they are wanted. A search or a chip opens every heading it finds something under and
//!   leaves the others out. A row is its icon, its name and a small mark for its kind. The first three
//!   headings are cyan, magenta and yellow (the operator: "We could do the RGB theme again with the
//!   sections or we could try CMY"): red, green and blue already say where a thing lives.
//! - MIDDLE, the picked one's details: the same ones the Grid opens at its right.
//! - RIGHT, this computer (apps/computer.rs), which closes.
//!
//! THE KEYBOARD: the arrow keys move through the list, Enter opens the picked one (a game or a
//! program starts, an app of ours opens its page, one not installed shows its licence first: Enter
//! never installs). From the search box too, so finding and starting an app needs no mouse.
//!
//! A WINDOW TOO NARROW for the columns shows one at a time, with Back.
//!
//! The Grid of covers (apps/library.rs) is the page's other look; both have the search and the chips.

use egui::{Rect, RichText, Ui, Vec2};
use humanity_core::i18n::{t, tf};
use serde::{Deserialize, Serialize};

use super::{computer, detail, entry_detail, game_detail, games, library, own_game, programs, Act, AppsState, Picked, Section};
use crate::games::{Launch, Store};
use crate::gui::theme::Theme;
use crate::gui::widgets::contents_list::{self, Did, Group};
use crate::gui::widgets::panes::{self, Arrange};
use crate::gui::widgets::tint_section::Tint;
use crate::gui::widgets::{self, cover_tile, icons, thumbnails};
use crate::gui::GuiState;

/// The list's four headings, in their order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Heading {
    /// HumanityOS's own apps.
    Ours,
    /// What is on this computer.
    Here,
    /// Programs of the catalog not found here.
    NotHere,
    /// What is only ever a website: the catalog's web apps, Help and Services.
    Websites,
}

impl Heading {
    pub const ALL: [Heading; 4] = [Heading::Ours, Heading::Here, Heading::NotHere, Heading::Websites];

    pub fn words(self) -> &'static str {
        match self {
            Heading::Ours => t("apps_shelf.list_ours"),
            Heading::Here => t("apps_shelf.list_here"),
            Heading::NotHere => t("apps_shelf.list_not_here"),
            Heading::Websites => t("apps_shelf.list_websites"),
        }
    }

    /// Its colour; none for the websites, which are no apps.
    pub fn tint(self) -> Option<Tint> {
        match self {
            Heading::Ours => Some(Tint::Cyan),
            Heading::Here => Some(Tint::Magenta),
            Heading::NotHere => Some(Tint::Yellow),
            Heading::Websites => None,
        }
    }
}

/// What kind of thing a row is: its mark at the row's end, and the words that say it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Ours,
    Game(Store),
    Program,
    Website,
    Added,
}

impl Kind {
    pub(super) fn of(state: &GuiState, picked: &Picked) -> Kind {
        match picked {
            Picked::Tool(_) => Kind::Ours,
            Picked::Game(Store::Added, _) => Kind::Added,
            Picked::Game(store, _) => Kind::Game(*store),
            Picked::App(_) => Kind::Program,
            Picked::Entry(i) => match state.tools.external_catalog.get(*i) {
                Some(e) if e.is_software() && !e.web_only() => Kind::Program,
                _ => Kind::Website,
            },
        }
    }

    fn words(self) -> String {
        match self {
            Kind::Ours => t("apps_shelf.kind_ours").to_string(),
            Kind::Game(store) => tf("apps_shelf.kind_game", &[("store", &store.name())]),
            Kind::Program => t("apps_shelf.kind_program").to_string(),
            Kind::Website => t("apps_shelf.kind_website").to_string(),
            Kind::Added => t("apps_shelf.part_added").to_string(),
        }
    }

    /// The mark's file in data/gui/icons/. None for our own: their heading says it.
    fn mark(self) -> Option<&'static str> {
        match self {
            Kind::Ours => None,
            Kind::Game(_) => Some("games"),
            Kind::Program => Some("window"),
            Kind::Website => Some("website"),
            Kind::Added => Some("user"),
        }
    }
}

/// What the list calls `picked`.
pub(super) fn name_of<'a>(state: &'a GuiState, picked: &Picked) -> &'a str {
    let apps = &state.tools.apps;
    match picked {
        Picked::Tool(i) => apps.own_tools.get(*i).map(|t| t.name.as_str()),
        Picked::Game(store, id) => apps.games.find(*store, id).map(|g| g.name.as_str()),
        Picked::App(id) => apps.programs.other(id).map(|a| a.name.as_str()),
        Picked::Entry(i) => state.tools.external_catalog.get(*i).map(|e| e.name.as_str()),
    }
    .unwrap_or_default()
}

/// Everything the list holds under each heading, A to Z after what stands first (the game), from the
/// parts' own orders (which the search and the chips narrowed already).
pub(super) fn gather(state: &GuiState, orders: &library::Orders) -> [Vec<Picked>; 4] {
    let apps = &state.tools.apps;
    let view = &state.prefs.settings.apps_view;
    let mut out: [Vec<Picked>; 4] = Default::default();
    let game = |i: &usize| apps.games.all.get(*i).map(|g| Picked::Game(g.store, g.id.clone()));
    if view.shows(Section::Tools) {
        out[0].extend(orders.tools.iter().map(|i| Picked::Tool(*i)));
    }
    if view.shows(Section::Games) {
        out[1].extend(orders.games.iter().filter_map(game));
    }
    if view.shows(Section::Added) {
        out[1].extend(orders.added.iter().filter_map(game));
    }
    if view.shows(Section::Programs) {
        out[1].extend(orders.others.iter().filter_map(|i| apps.programs.others().get(*i)).map(|a| Picked::App(a.id.clone())));
        for i in &orders.programs {
            let web = state.tools.external_catalog.get(*i).is_some_and(|e| e.web_only());
            out[if apps.programs.installed(*i).is_some() { 1 } else if web { 3 } else { 2 }].push(Picked::Entry(*i));
        }
    }
    for part in [Section::Help, Section::Services] {
        if view.shows(part) {
            out[3].extend(orders.of(part).iter().map(|i| Picked::Entry(*i)));
        }
    }
    let first = |p: &Picked| matches!(p, Picked::Tool(i) if apps.own_tools.get(*i).is_some_and(|t| t.first));
    for list in &mut out {
        list.sort_by_cached_key(|p| (!first(p), name_of(state, p).to_lowercase()));
    }
    out
}

/// Whether a search or a chip has the list down to what it finds.
fn searching(state: &GuiState) -> bool {
    !state.tools.apps.search.trim().is_empty() || state.prefs.settings.apps_view.section.is_some()
}

/// The headings drawn, each with its rows and whether it is open: all four, or, while a search or
/// a chip narrows the list, only the ones it found something under, all open.
fn headings(state: &GuiState) -> Vec<(Heading, &[Picked], bool)> {
    let page = &state.tools.apps;
    let view = &state.prefs.settings.apps_view;
    let searching = searching(state);
    let narrowed = searching || view.installed_only;
    let every = Heading::ALL.iter().zip(&page.orders.contents).map(|(h, l)| (*h, l.as_slice(), searching || !view.folded.contains(h)));
    every.filter(|(_, l, _)| !narrowed || !l.is_empty()).collect()
}

/// What Enter, or a double press, does for `picked`: what its details' main button does. `None`
/// when there is nothing to start from here.
pub(super) fn open_act(state: &GuiState, picked: &Picked) -> Option<Act> {
    let apps = &state.tools.apps;
    match picked {
        Picked::Tool(i) => match apps.own_tools.get(*i)? {
            game if game.is_the_game() => humanity_core::platform::device::has(humanity_core::platform::device::Capability::World3d).then_some(Act::EnterWorld),
            tool => tool.gui_page().map(Act::OpenPage),
        },
        Picked::Game(store, id) => apps.games.find(*store, id).filter(|g| g.play.is_some()).map(|g| Act::Play(g.clone())),
        Picked::App(id) => Some(Act::StartApp(id.clone())),
        Picked::Entry(i) => {
            let e = state.tools.external_catalog.get(*i)?;
            match apps.programs.installed(*i) {
                Some(found) => found.launch.is_some().then_some(Act::Launch(*i)),
                None if programs::tile_installs(&apps.programs, e, *i) => Some(Act::InstallFromTile(*i)),
                None if programs::downloads(e) => Some(Act::Web(e.download_page().to_string())),
                None => Some(Act::Web(e.url.clone())),
            }
        }
    }
}

/// The columns at their narrowest, and the shares they open at: the list, the details, this
/// computer.
const NARROWEST: f32 = 270.0;
const SHARES: [f32; 3] = [0.25, 0.49, 0.26];
const SHARES_TWO: [f32; 2] = [0.32, 0.68];
/// The details' widest line, so a wide screen does not stretch a sentence across it.
const READABLE: f32 = 860.0;

/// The page's head and its columns.
pub(super) fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) -> Vec<Act> {
    let mut acts = Vec::new();
    library::ensure_orders(state);
    let bring = keys(ctx, state, &mut acts);
    ctx.root_ui(|root| {
        egui::Panel::top("apps_list_head").frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(egui::Margin { left: theme.card_padding as i8, right: theme.card_padding as i8, top: theme.spacing_md as i8, bottom: 0 })).show(root, |ui| head(ui, theme, state, &mut acts));
        library::ensure_orders(state);
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding)).show(root, |ui| columns(ui, theme, state, bring, &mut acts));
    });
    acts
}

/// The title, the search, List or Grid, this computer, Refresh; then the chips.
fn head(ui: &mut Ui, theme: &Theme, state: &mut GuiState, acts: &mut Vec<Act>) {
    use crate::gui::widgets::shelf;
    let mut view = state.prefs.settings.apps_view.clone();
    let mut refresh = false;
    // On a phone the search has the title's line and the pills one of their own, so a wrap never
    // parts List from Grid.
    let phone = ui.available_width() < 2.0 * NARROWEST;
    if phone {
        ui.horizontal(|ui| title(ui, theme, &mut state.tools.apps.search));
    }
    ui.horizontal_wrapped(|ui| {
        if !phone {
            title(ui, theme, &mut state.tools.apps.search);
            ui.add_space(theme.spacing_md);
        }
        if let Some(l) = shelf::layout_pills(ui, theme, view.shown_as, [t("apps_shelf.list_hint"), t("apps_shelf.grid_hint")]) {
            view.shown_as = l;
        }
        ui.add_space(theme.spacing_md);
        let shown = computer_shown(state);
        if library::chip(ui, theme, t("apps_computer.title"), shown, None, t("apps_computer.show_hint")) {
            view.computer_closed = shown;
            state.tools.apps.computer.alone = !shown;
        }
        ui.add_space(theme.spacing_md);
        refresh = widgets::Button::ghost(t("common.refresh")).tooltip(t("apps_shelf.refresh_hint")).show(ui, theme);
        if let Some((words, problem)) = &state.tools.apps.status {
            let color = if *problem { theme.warning() } else { theme.text_secondary() };
            ui.label(RichText::new(words).size(theme.font_size_small).color(color));
        }
    });
    super::cannot_start_notice(ui, theme);
    ui.add_space(theme.spacing_xs);
    library::chips(ui, theme, state, &mut view);
    if refresh {
        super::refresh(state);
    }
    if view != state.prefs.settings.apps_view {
        acts.push(Act::View(view));
    }
}

/// The page's name and the search.
fn title(ui: &mut Ui, theme: &Theme, search: &mut String) {
    ui.label(RichText::new(t("nav.apps")).size(theme.font_size_title).color(theme.text_primary()));
    ui.add_space(theme.spacing_md);
    crate::gui::widgets::shelf::search_box(ui, search, t("apps_shelf.search"));
}

/// Whether this computer's column is on the screen now.
fn computer_shown(state: &GuiState) -> bool {
    if state.tools.apps.one_column {
        state.tools.apps.computer.alone
    } else {
        !state.prefs.settings.apps_view.computer_closed
    }
}

fn columns(ui: &mut Ui, theme: &Theme, state: &mut GuiState, bring: bool, acts: &mut Vec<Act>) {
    let computer = !state.prefs.settings.apps_view.computer_closed;
    let n = if computer { 3 } else { 2 };
    let room = ui.available_width();
    // Two columns are the least that is worth having side by side; this computer gives way first.
    state.tools.apps.one_column = room < 2.0 * NARROWEST + theme.spacing_md;
    if state.tools.apps.one_column {
        one_column(ui, theme, state, bring, acts);
        return;
    }
    let n = if room < 3.0 * NARROWEST + 2.0 * theme.spacing_md { n.min(2) } else { n };
    let defaults: &[f32] = if n == 3 { &SHARES } else { &SHARES_TWO };
    let mut shares = panes::checked(&state.prefs.settings.apps_view.columns, defaults);
    let moved = {
        let state: &GuiState = state;
        panes::show(ui, theme, egui::Id::unique("apps_columns"), Arrange::Across, &mut shares, defaults, NARROWEST, |ui, i, _| match i {
            0 => list(ui, theme, state, bring, acts),
            1 => details(ui, theme, state, acts),
            _ => computer::column(ui, theme, state, acts),
        })
    };
    if moved.changed {
        state.prefs.settings.apps_view.columns = shares;
    }
    state.prefs.settings_dirty |= moved.settled;
}

/// A narrow window or a phone: the list; or what was picked, or this computer, with Back.
fn one_column(ui: &mut Ui, theme: &Theme, state: &GuiState, bring: bool, acts: &mut Vec<Act>) {
    let page = &state.tools.apps;
    if page.selected.is_none() && !page.computer.alone {
        list(ui, theme, state, bring, acts);
        return;
    }
    if widgets::Button::secondary(t("nav.back")).tooltip(t("apps_shelf.back_to_list_hint")).show(ui, theme) {
        acts.push(Act::BackToList);
    }
    ui.add_space(theme.spacing_sm);
    if page.computer.alone {
        computer::column(ui, theme, state, acts);
    } else {
        details(ui, theme, state, acts);
    }
}

/// The list.
fn list(ui: &mut Ui, theme: &Theme, state: &GuiState, bring: bool, acts: &mut Vec<Act>) {
    let page = &state.tools.apps;
    let shown = headings(state);
    let reading = page.programs.found.is_none() || page.games.found.is_none();
    if shown.is_empty() {
        quiet(ui, theme, if reading { t("apps_shelf.programs_reading") } else { t("apps_shelf.list_none_match") });
        return;
    }
    let empty = if reading { t("apps_shelf.programs_reading") } else { t("apps_shelf.list_empty") };
    let folds = !searching(state);
    let groups: Vec<Group> = shown.iter().map(|(h, l, open)| Group { title: h.words(), rows: l.len(), open: *open, folds, empty, tint: h.tint() }).collect();
    let chosen = page.selected.as_ref().and_then(|p| shown.iter().enumerate().find_map(|(g, (_, l, _))| l.iter().position(|x| x == p).map(|r| (g, r))));
    let did = contents_list::show(
        ui,
        theme,
        "apps_contents",
        state.prefs.settings.reduce_motion,
        &groups,
        chosen,
        bring,
        contents_list::Rows::default(),
        |g, r| name_of(state, &shown[g].1[r]).to_string(),
        |g, r| Kind::of(state, &shown[g].1[r]).words(),
        |ui, rect, g, r| line(ui, theme, state, rect, &shown[g].1[r], shown[g].0 == Heading::NotHere),
    );
    for d in did {
        match d {
            Did::Fold(g) => acts.push(Act::FoldHeading(shown[g].0)),
            Did::Pick(g, r) => acts.push(Act::Select(shown[g].1[r].clone())),
            Did::Open(g, r) => {
                acts.push(Act::Select(shown[g].1[r].clone()));
                acts.extend(open_act(state, &shown[g].1[r]));
            }
            Did::Move { .. } => {}
        }
    }
}

/// One row: its icon, its name, and its kind's mark at the end.
fn line(ui: &mut Ui, theme: &Theme, state: &GuiState, rect: Rect, picked: &Picked, quiet: bool) {
    let side = (rect.height() * 0.72).round();
    let icon = Rect::from_center_size(egui::pos2(rect.left() + side / 2.0, rect.center().y), Vec2::splat(side));
    row_icon(ui, theme, state, icon, picked);
    let mut end = rect.right();
    if let Some(mark) = Kind::of(state, picked).mark().and_then(icons::named) {
        let s = theme.font_size_small + theme.spacing_xs;
        let at = Rect::from_center_size(egui::pos2(end - s / 2.0, rect.center().y), Vec2::splat(s));
        mark.paint(ui.painter(), at, theme.text_muted());
        end = at.left() - theme.spacing_sm;
    }
    let colour = if quiet { theme.text_secondary() } else { theme.text_primary() };
    let left = icon.right() + theme.spacing_md;
    let words = contents_list::fitted(ui, name_of(state, picked), theme.font_size_body, end - left, colour);
    ui.painter().galley(egui::pos2(left, rect.center().y - words.size().y / 2.0), words, colour);
}

/// The icon at a row's start: the page's own for one of ours, the picture the store or the program
/// keeps on this computer, else its first letter on a panel of its own colour.
fn row_icon(ui: &Ui, theme: &Theme, state: &GuiState, rect: Rect, picked: &Picked) {
    let apps = &state.tools.apps;
    let whole = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    let own = |(tex, size): (egui::TextureId, Vec2)| {
        let k = rect.width() / size.x.max(size.y).max(1.0);
        ui.painter().image(tex, Rect::from_center_size(rect.center(), size * k), whole, egui::Color32::WHITE);
    };
    match picked {
        Picked::Tool(i) => {
            let icon = apps.own_tools.get(*i).and_then(|t| t.mark()).or_else(|| icons::named("humanity"));
            if let Some(icon) = icon {
                icon.paint(ui.painter(), rect, theme.accent());
            }
            return;
        }
        Picked::Game(store, id) => {
            if let Some(game) = apps.games.find(*store, id) {
                if let Some(icon) = apps.games.icon_of(game) {
                    return own(icon);
                }
                let cover = apps.covers.tile_of(game).or_else(|| game.details.art.cover.as_deref().and_then(|p| thumbnails::get(ui.ctx(), p, 128.0)));
                if let Some((tex, size)) = cover {
                    ui.painter().image(tex, rect, cover_tile::fill_uv(size, rect.size()), egui::Color32::WHITE);
                    return;
                }
            }
        }
        Picked::Entry(i) => {
            if let Some(icon) = apps.programs.icon_of(*i) {
                return own(icon);
            }
        }
        Picked::App(id) => {
            if let Some(icon) = apps.programs.other_icon(id) {
                return own(icon);
            }
        }
    }
    let name = name_of(state, picked);
    cover_tile::paint_letter(ui.painter(), theme, rect, name);
}

/// The middle column: the picked one's details, or how the page works while nothing is picked.
fn details(ui: &mut Ui, theme: &Theme, state: &GuiState, acts: &mut Vec<Act>) {
    let page = &state.tools.apps;
    widgets::fling::vertical(ui, "apps_list_details", state.prefs.settings.reduce_motion, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
        let clear = theme.spacing_lg.round().clamp(0.0, 127.0) as i8;
        egui::Frame::NONE.inner_margin(egui::Margin { left: theme.spacing_sm as i8, right: clear, top: theme.spacing_sm as i8, bottom: 0 }).show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(READABLE));
            match &page.selected {
                None => welcome(ui, theme, state, acts),
                Some(Picked::Tool(i)) => match page.own_tools.get(*i) {
                    Some(game) if game.is_the_game() => own_game::body(ui, theme, page, game, acts),
                    Some(tool) => detail::tool_body(ui, theme, tool, acts),
                    None => {}
                },
                Some(Picked::Game(..)) => {
                    if let Some(game) = page.selected_game() {
                        game_detail::body(ui, theme, page, game, acts);
                        quiet(ui, theme, games::not_affiliated());
                    }
                }
                Some(Picked::App(id)) => {
                    if let Some(app) = page.programs.other(id) {
                        app_body(ui, theme, page, app, acts);
                    }
                }
                Some(Picked::Entry(i)) => {
                    let Some(e) = state.tools.external_catalog.get(*i) else { return };
                    // Before anything can be pressed: in danger, the emergency number first.
                    if e.section == "help" {
                        widgets::body_hint(ui, theme, programs::help_line());
                        ui.add_space(theme.spacing_sm);
                    }
                    entry_detail::body(ui, theme, &page.programs, *i, e, acts);
                    if e.is_software() {
                        if page.programs.installed(*i).is_none() && !e.web_only() {
                            ui.label(RichText::new(programs::safety_line()).size(theme.font_size_small).color(theme.text_primary()));
                        }
                        quiet(ui, theme, programs::not_affiliated());
                    }
                }
            }
        });
    });
}

fn quiet(ui: &mut Ui, theme: &Theme, words: &str) {
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.text_muted())).wrap());
}

/// Nothing picked: what to do, what may be added, and how the page works, folded as on the Grid.
fn welcome(ui: &mut Ui, theme: &Theme, state: &GuiState, acts: &mut Vec<Act>) {
    ui.label(RichText::new(t("apps_shelf.list_pick")).size(theme.font_size_title).color(theme.text_primary()));
    ui.add(egui::Label::new(RichText::new(t("apps_shelf.list_pick_line")).size(theme.font_size_body).color(theme.text_secondary())).wrap());
    ui.add_space(theme.spacing_md);
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::primary(t("apps_shelf.add")).tooltip(t("apps_shelf.add_hint")).show(ui, theme) {
            acts.push(Act::Add);
        }
    });
    ui.add_space(theme.spacing_lg);
    if widgets::how_it_works::toggle(ui, theme, state.prefs.settings.apps_how_open) {
        acts.push(Act::HowItWorks);
    }
    if state.prefs.settings.apps_how_open {
        acts.extend(library::how_it_works(ui, theme, state));
    }
    ui.add_space(theme.spacing_sm);
    library::covers_switch(ui, theme, state, acts);
    quiet(ui, theme, games::not_affiliated());
    quiet(ui, theme, programs::not_affiliated());
}

/// An app of Windows' own list: its banner, Launch and Show in folder, and where it is.
pub(super) fn app_body(ui: &mut Ui, theme: &Theme, page: &AppsState, app: &crate::software::start_menu::StartApp, acts: &mut Vec<Act>) {
    use crate::gui::widgets::shelf;
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, (width / 3.1).round().max(80.0)), egui::Sense::hover());
    cover_tile::paint_cover(ui.painter(), theme, rect, None, page.programs.other_icon(&app.id), &app.name, &app.name, theme.font_size_title, theme.border_radius_lg);
    ui.add_space(theme.spacing_sm);
    ui.horizontal(|ui| {
        let (mark, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_body), egui::Sense::hover());
        icons::paint_check(ui.painter(), mark, theme.success());
        ui.label(RichText::new(t("apps_shelf.installed")).size(theme.font_size_small).color(theme.success()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::Button::ghost(t("common.close")).size(widgets::ButtonSize::Small).tooltip(t("apps_shelf.close_hint")).show(ui, theme) {
                acts.push(Act::CloseDetails);
            }
        });
    });
    ui.add_space(theme.spacing_xs);
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::primary(t("apps_shelf.launch")).size(widgets::ButtonSize::Large).tooltip(t("apps_shelf.start_listed_hint")).show(ui, theme) {
            acts.push(Act::StartApp(app.id.clone()));
        }
        if let Some(program) = &app.program {
            if widgets::Button::ghost(t("chat.transfer_rows.show_in_folder")).tooltip(t("apps_shelf.show_in_folder_hint")).show(ui, theme) {
                acts.push(Act::Open(Launch::ShowInFolder(program.clone())));
            }
        }
    });
    ui.add_space(theme.spacing_sm);
    let mut rows = Vec::new();
    if let Some(program) = &app.program {
        rows.push((t("apps_shelf.program"), program.display().to_string()));
    }
    rows.push((t("apps_shelf.found_in"), t("apps_shelf.via_start_menu").to_string()));
    shelf::facts(ui, theme, "apps_listed_facts", &rows);
}

/// The arrow keys and Enter, unless something else on the page is being typed in. True when the
/// pick moved, so the list brings it into sight.
fn keys(ctx: &egui::Context, state: &mut GuiState, acts: &mut Vec<Act>) -> bool {
    use egui::{Key, Modifiers};
    let page = &state.tools.apps;
    if page.games.picker.is_some() || page.games.viewer.is_some() || page.games.renaming.is_some() {
        return false;
    }
    let search = widgets::shelf::search_id();
    if ctx.memory(|m| m.focused()).is_some_and(|f| f != search) {
        return false;
    }
    let lines: Vec<&Picked> = headings(state).into_iter().filter(|(_, _, open)| *open).flat_map(|(_, l, _)| l).collect();
    if lines.is_empty() {
        return false;
    }
    let (down, up, enter) = ctx.input_mut(|i| {
        // Held down, Enter opens a thing once. Asked before the press is taken out of the events.
        let held = i.events.iter().any(|e| matches!(e, egui::Event::Key { key: Key::Enter, repeat: true, .. }));
        (i.count_and_consume_key(Modifiers::NONE, Key::ArrowDown), i.count_and_consume_key(Modifiers::NONE, Key::ArrowUp), i.consume_key(Modifiers::NONE, Key::Enter) && !held)
    });
    let at = page.selected.as_ref().and_then(|p| lines.iter().position(|l| *l == p));
    let go = match at {
        Some(i) if down + up > 0 => Some((i + down).saturating_sub(up).min(lines.len() - 1)),
        // Nothing picked, or what was picked is not in this list: the first one.
        None if down > 0 || enter => Some(0),
        _ => None,
    };
    if let (Some(i), true) = (at, enter && down + up == 0) {
        acts.extend(open_act(state, lines[i]));
    }
    let Some(i) = go else { return false };
    let picked = lines[i].clone();
    super::select(&mut state.tools.apps, picked);
    true
}
