//! THE GAME PAGE: where you play (2026-12-31, docs/design/top-menu-and-game-pages.md section 12).
//!
//! WHY. The operator, 2026-12-29, of the menu: "Yeah, Play just takes me to the avatar page." Which world you go into was asked
//! in two places, a banner on Avatar and half of the character picker, and neither was called what it is. So the Game corner
//! opens this page, which holds every place a person can play in; Avatar is only you, and the character picker only asks who.
//!
//! WHAT IS ON IT, from the top, all of it one screen at 1280 by 720:
//! - THE WORLD YOU WERE IN LAST, large: its picture, its name, who goes in, and one button, Continue. For somebody who has not
//!   played yet it is the world they have not made, and the button says Start.
//! - WAITING FOR YOU, beside it: at most three lines, only about that world and only what is true for this person in it. With
//!   nothing waiting the whole part is gone ([`waiting`]).
//! - THE OTHER PLACES, each a card with a picture: their own worlds, the one they can still make, and the servers, with how many
//!   people are in each; then a friend's server, added by its address.
//! - THE GEAR on a place opens what it is under it: its rules, and for the server you are on where you live there.
//!
//! WHAT IS DATA: the pictures, the sizes and how many lines may wait are data/gui/game_page.ron, read again when saved.
//!
//! A COMPUTER WITHOUT THE 3D WORLD (a phone): the page shows the places, and where the button would be it says what it needs and
//! what works instead.
//!
//! COST: the saves folder is read once each time the page opens. Every server in the list is asked what it says of itself once
//! in half a minute while the page shows, one at a time, off the frame.
//!
//! THE WEBSITE: /game shows the same servers with how many people are in each (web/pages/game.html, game-app.js). No game runs in
//! a browser, so its large button is the download.

use std::collections::BTreeMap;
use std::sync::Arc;

use egui::{Color32, Rect, RichText, Sense, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn, tf};
use humanity_core::platform::device::{self, Capability};
use serde::Deserialize;

use crate::gui::gameplay_levels;
use crate::gui::history::Place as Step;
use crate::gui::kept_json::KeptRon;
use crate::gui::pages::where_you_live as wyl;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cards, cover_tile, icons, thumbnails, Button, ButtonSize, Hint};
use crate::gui::{connections, GuiState, How, SettingsCategory};

pub mod home_here;
pub mod places;
pub mod servers;

use places::Place;

// ── The file ──

/// data/gui/game_page.ron.
#[derive(Clone, Debug, Deserialize)]
pub struct Look {
    pictures: Pictures,
    large_share: f32,
    large_high: (f32, f32),
    large_tall: f32,
    beside_from: f32,
    card_least: f32,
    card_shape: f32,
    card_tall: f32,
    waiting_most: usize,
}

/// Files in data/gui/pictures.
#[derive(Clone, Debug, Deserialize)]
struct Pictures {
    own: String,
    new: String,
    here: String,
    server: String,
    #[serde(default)]
    servers: BTreeMap<String, String>,
}

static FILE: KeptRon<Look> = KeptRon::new();
/// The file as it ships, for a copy that does not read: a slip in Notepad never keeps somebody out of their world.
static SHIPPED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/game_page.ron"));

impl Look {
    fn read() -> Arc<Look> {
        FILE.get("gui/game_page.ron").unwrap_or_else(|| Arc::new(Self::shipped()))
    }

    fn shipped() -> Look {
        humanity_core::embedded_data::note_builtin_copy("gui/game_page.ron", "it is missing or does not read");
        ron::from_str(SHIPPED).expect("data/gui/game_page.ron reads (game_tests.rs)")
    }

    /// The picture of `place`: a file's name in data/gui/pictures.
    fn picture(&self, state: &GuiState, place: &Place) -> &str {
        match place {
            Place::Own(_) => &self.pictures.own,
            Place::New => &self.pictures.new,
            Place::Server(id) => {
                let row = servers::row(state, id);
                let own = row.as_ref().and_then(|r| self.pictures.servers.get(r.address()));
                own.unwrap_or(if row.is_some_and(|r| r.current) { &self.pictures.here } else { &self.pictures.server })
            }
        }
    }
}

// ── What the page was asked to do ──

/// Done once the page is drawn.
#[derive(Clone, Debug, PartialEq)]
enum Press {
    Play(Place),
    /// Talk to this server, so that its world can be entered.
    Connect(servers::Row),
    /// The character picker: somebody else, or a new look.
    Who,
    AddServer,
    /// Settings, where the rules of their own worlds are.
    Rules,
    /// Your home, at what needs a hand there.
    HomeNeeds,
    /// Avatar, at the quests.
    Quests,
    /// Open what the gear of this place opens, or shut it.
    Gear(Place),
    /// The world is getting ready to be gone into: stay on the pages after all.
    Stay,
}

fn act(ctx: &egui::Context, state: &mut GuiState, press: Press) {
    match press {
        Press::Play(place) => places::play(state, &place),
        Press::Stay => {
            if let Some(ready) = state.world.getting_ready.as_mut() {
                ready.stay = true;
            }
        }
        Press::Connect(row) => {
            if state.switch_to_server(&row.url, &row.name) == connections::Switched::Locked {
                state.shell.pending_notices.push(connections::unlock_to_switch().to_string());
            }
        }
        Press::Who => super::avatar::enter_world(state, true),
        Press::AddServer => state.chat.show_add_server_modal = true,
        Press::Rules => state.go_to(Step::settings(SettingsCategory::Gameplay), How::From),
        Press::HomeNeeds => state.go_your_home_at("needs", How::From),
        Press::Quests => state.go_avatar_at("quests", How::From),
        Press::Gear(place) => {
            let open = (geared(ctx).as_ref() != Some(&place)).then_some(place);
            set_gear(ctx, open);
        }
    }
}

fn gear_id() -> egui::Id {
    egui::Id::unique("game_page_gear")
}

/// Open what the gear of `place` opens, and shut any other.
pub(crate) fn set_gear(ctx: &egui::Context, place: Option<Place>) {
    ctx.data_mut(|d| d.insert_temp(gear_id(), place));
}

/// The place whose gear is open.
fn geared(ctx: &egui::Context) -> Option<Place> {
    ctx.data(|d| d.get_temp::<Option<Place>>(gear_id())).flatten()
}

// ── The page ──

/// Was the page not drawn on the last pass of this window: it has just been opened?
fn just_opened(ctx: &egui::Context) -> bool {
    let id = egui::Id::unique("game_page_drawn");
    let now = ctx.cumulative_pass_nr();
    let was = ctx.data_mut(|d| std::mem::replace(d.get_temp_mut_or(id, u64::MAX), now));
    was == u64::MAX || now.saturating_sub(was) > 1
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if just_opened(ctx) || !state.player.launcher_homes_loaded {
        places::load_homes(state);
    }
    let rows = servers::rows(state);
    servers::ask(state, &rows);
    show(ctx, theme, state);
    // The servers' answers come between two frames nobody asked for.
    if state.servers.server_info_loader.is_some() {
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
    }
}

/// The page over the saves and the servers' answers as they are known, asking no address on the network for anything (the tests
/// and the pictures draw it so).
pub(crate) fn show(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if servers::rows(state).iter().any(|r| r.live) {
        home_here::ask(state);
    }
    let look = Look::read();
    let mut press = None;
    ctx.root_ui(|root| egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
        egui::ScrollArea::vertical().id_salt("game_page").auto_shrink([false, false]).show(ui, |ui| {
            draw_page(ui, theme, state, &look, &mut press);
        });
    }));
    if state.chat.show_add_server_modal {
        super::chat::draw_add_server_modal(ctx, theme, state);
    }
    if let Some(press) = press {
        act(ctx, state, press);
    }
}

fn draw_page(ui: &mut Ui, theme: &Theme, state: &mut GuiState, look: &Look, press: &mut Option<Press>) {
    let large = places::large(state);
    let open = geared(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("nav.game")).size(theme.font_size_title).color(theme.text_primary())).hint("nav.game_hint");
        widgets::row_gap(ui, theme.spacing_md);
        super::your_home::take_me_home(ui, theme, state);
    });
    ui.add_space(theme.spacing_sm);
    crate::gui::world_line::draw_who_may_enter(ui, theme, state);
    crate::gui::world_line::draw_card(ui, theme, state);
    if crate::gui::world_line::joins_from_outside(state) {
        *press = servers::rows(state).into_iter().find(|r| r.live).map(|r| Press::Play(Place::Server(r.id)));
    }
    large_card(ui, theme, state, look, &large, press);
    ui.add_space(theme.spacing_sm);
    if open.as_ref() == Some(&large) {
        details(ui, theme, state, &large, press);
        ui.add_space(theme.spacing_sm);
    }

    let others = places::others(state, &large);
    ui.label(RichText::new(t("game.others")).size(theme.font_size_heading).color(theme.text_primary())).hint("game.others_hint");
    ui.add_space(theme.spacing_xs);
    let shown: &GuiState = state;
    cards::Grid::new("game_places").min_width(look.card_least).gap(theme.spacing_md).show(ui, theme, others.len() + 1, |ui, i| match others.get(i) {
        Some(place) => small_card(ui, theme, shown, look, place, press),
        None => add_card(ui, theme, press),
    });
    if let Some(place) = open.filter(|p| others.contains(p)) {
        ui.add_space(theme.spacing_sm);
        details(ui, theme, state, &place, press);
    }
}

/// A place's name.
fn name(state: &GuiState, place: &Place) -> String {
    match place {
        Place::Own(world) => world.clone(),
        Place::New => t("game.new_world").to_string(),
        Place::Server(id) => servers::row(state, id).map(|r| r.name).unwrap_or_default(),
    }
}

/// The line under a place's name.
fn line(state: &GuiState, place: &Place) -> String {
    match place {
        Place::Own(world) => {
            let who = places::character_of(state, world);
            // A save with no time on it (only the character is kept, "Start every session from the default home") says none.
            match places::home(state, world).map(|h| h.timestamp).filter(|at| *at > 0) {
                Some(at) => tf("game.own_line", &[("who", &who), ("when", &places::last_played(at))]),
                None => tf("game.own_line_undated", &[("who", &who)]),
            }
        }
        Place::New => t("game.new_line").to_string(),
        Place::Server(id) => servers::row(state, id).map(|r| servers::line(state, &r)).unwrap_or_default(),
    }
}

/// What its button does that its name and picture do not say: on a server that does not let this person in yet, it opens a world of their own.
fn opens_own(state: &GuiState, place: &Place) -> Option<&'static str> {
    let Place::Server(id) = place else { return None };
    let theirs = servers::row(state, id).is_some_and(|r| r.live) && crate::gui::world_line::opens_their_own(state);
    theirs.then(|| t("game.opens_own"))
}

/// Is this person in that place's world right now?
fn is_in(state: &GuiState, place: &Place) -> bool {
    state.world.world_entered && places::large(state) == *place
}

fn paint_picture(ui: &Ui, theme: &Theme, look: &Look, state: &GuiState, place: &Place, rect: Rect) {
    let file = look.picture(state, place);
    // A name that would leave the pictures' folder is no picture.
    let path = (!file.contains(['/', '\\', ':']) && file != "..").then(|| humanity_core::storage::data_dir().join("gui").join("pictures").join(file));
    let picture = path.and_then(|p| thumbnails::get(ui.ctx(), &p, rect.width()));
    cover_tile::paint_cover(ui.painter(), theme, rect, picture, None, "", &name(state, place), theme.font_size_title, theme.border_radius);
}

fn title(ui: &mut Ui, theme: &Theme, words: &str, size: f32) {
    ui.add(egui::Label::new(RichText::new(words).size(size).strong().color(theme.text_primary())).wrap().selectable(false));
}

/// A small muted line.
fn small(ui: &mut Ui, theme: &Theme, words: &str) {
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary())).wrap().selectable(false));
}

/// "Name: value", one of a place's facts.
fn fact(ui: &mut Ui, theme: &Theme, label: &str, value: &str) {
    if value.trim().is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(humanity_core::words::label_alone(label)).size(theme.font_size_small).color(theme.text_muted()));
        ui.label(RichText::new(value).size(theme.font_size_small).color(theme.text_primary()));
    });
}

/// The rules that stand apart (Peaceful or Combat), each in its one plain sentence's key, for the levels in `saved`.
fn briefs(saved: &BTreeMap<String, String>) -> Vec<String> {
    let apart = gameplay_levels::file().settings.iter().filter(|s| s.apart);
    apart.filter_map(|s| s.level(gameplay_levels::level_of(saved, &s.id))?.brief.clone()).collect()
}

/// The button that goes into `place`, in `words`, or what stands in its way.
fn way_in(ui: &mut Ui, theme: &Theme, state: &GuiState, place: &Place, words: &str, size: ButtonSize, press: &mut Option<Press>) {
    let row = if let Place::Server(id) = place { servers::row(state, id) } else { None };
    match row {
        Some(row) if row.current && !row.live => {
            Button::primary(t("game.connecting")).size(size).disabled(true).hint("game.connecting_hint").show(ui, theme);
        }
        Some(row) if !row.live => {
            if Button::secondary(t("game.connect")).size(size).hint("game.connect_hint").show(ui, theme) {
                *press = Some(Press::Connect(row));
            }
        }
        _ => {
            if Button::primary(words).size(size).hint("game.play_hint").show(ui, theme) {
                *press = Some(Press::Play(place.clone()));
            }
        }
    }
}

/// The gear: a place's rules, and the rest of what it is.
fn gear(ui: &mut Ui, theme: &Theme, place: &Place, press: &mut Option<Press>) {
    let open = geared(ui.ctx()).as_ref() == Some(place);
    let side = (theme.font_size_body * 1.9).max(widgets::touch::min(ui).y);
    let (rect, resp) = icons::icon_button(ui, side);
    let resp = resp.called(t("game.gear")).hint("game.gear_hint");
    let lit = open || resp.hovered() || resp.has_focus();
    let ink: Color32 = if open { theme.accent() } else if lit { theme.text_strong() } else { theme.text_secondary() };
    if lit {
        ui.painter().rect_filled(rect, theme.border_radius, theme.hover_over(theme.bg_card()));
    }
    icons::paint_cog(ui.painter(), rect.shrink(side * 0.2), ink);
    if resp.clicked() {
        *press = Some(Press::Gear(place.clone()));
    }
}

// ── The world you were in last ──

fn large_card(ui: &mut Ui, theme: &Theme, state: &GuiState, look: &Look, place: &Place, press: &mut Option<Press>) {
    widgets::card(ui, theme, |ui| {
        let room = ui.available_width();
        ui.set_min_width(room);
        let beside = room >= look.beside_from;
        let wide = if beside { room * look.large_share } else { room };
        let (least, most) = look.large_high;
        let high = (wide * 9.0 / 16.0).min(ui.ctx().content_rect().height() * look.large_tall).clamp(least, most.max(least));
        let picture = |ui: &mut Ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(wide, high), Sense::hover());
            paint_picture(ui, theme, look, state, place, rect);
        };
        if beside {
            ui.horizontal_top(|ui| {
                picture(ui);
                ui.add_space(theme.spacing_md);
                ui.vertical(|ui| large_words(ui, theme, state, look, place, press));
            });
        } else {
            picture(ui);
            ui.add_space(theme.spacing_sm);
            large_words(ui, theme, state, look, place, press);
        }
    });
}

fn large_words(ui: &mut Ui, theme: &Theme, state: &GuiState, look: &Look, place: &Place, press: &mut Option<Press>) {
    title(ui, theme, &name(state, place), theme.font_size_title);
    if is_in(state, place) {
        cards::status_badge(ui, theme, t("game.in_it"), theme.success());
    }
    ui.add(egui::Label::new(RichText::new(line(state, place)).size(theme.font_size_body).color(theme.text_secondary())).wrap());
    if let (Place::Server(_), Some(who)) = (place, places::who(state, place)) {
        ui.add(egui::Label::new(RichText::new(tf("game.as", &[("who", &who)])).size(theme.font_size_body).color(theme.text_secondary())).wrap());
    }
    ui.add_space(theme.spacing_md);
    if !device::has(Capability::World3d) {
        widgets::alert(ui, theme, widgets::AlertKind::Info, t(device::notice_key(Capability::World3d)));
    } else if let Some(ready) = &state.world.getting_ready {
        // Continue was pressed: where it stood, how far along the world is. It opens by itself.
        ui.add(egui::Label::new(RichText::new(&ready.line).size(theme.font_size_body).color(theme.text_primary())).wrap());
        ui.add(egui::ProgressBar::new(ready.done).fill(theme.accent()).animate(true));
        ui.add_space(theme.spacing_sm);
        if Button::secondary(t("world_prep.cancel")).hint("world_prep.cancel_hint").show(ui, theme) {
            *press = Some(Press::Stay);
        }
    } else {
        ui.horizontal_wrapped(|ui| {
            // The same two words as on the door beside the Game corner (pages/menu/door.rs).
            let words = if *place == Place::New { t("realm.door_start") } else { t("realm.door_continue") };
            way_in(ui, theme, state, place, words, ButtonSize::Large, press);
            if *place != Place::New && Button::secondary(t("game.who")).size(ButtonSize::Large).hint("game.who_hint").show(ui, theme) {
                *press = Some(Press::Who);
            }
            gear(ui, theme, place, press);
        });
        if let Some(said) = opens_own(state, place) {
            ui.add(egui::Label::new(RichText::new(said).size(theme.font_size_body).color(theme.text_primary())).wrap());
        }
    }
    let waits = waiting(state, place);
    if waits.is_empty() {
        return;
    }
    ui.add_space(theme.spacing_md);
    ui.label(RichText::new(t("game.waiting")).size(theme.font_size_heading).color(theme.text_primary()));
    for (words, to) in waits.into_iter().take(look.waiting_most) {
        let words = RichText::new(words).size(theme.font_size_body).color(theme.accent());
        if ui.add(egui::Label::new(words).wrap().selectable(false).sense(Sense::click())).hint("game.waiting_hint").clicked() {
            *press = Some(to);
        }
    }
}

/// What waits for this person in `place`, each with where a press on it goes: only what is true for them there. Somebody with
/// no home there reads nothing about homes (the operator, 2026-12-29: "No one is going to have a home on the mmo to have
/// plants. Are they still going to get prompts?"), but a server's owner reads that one can be theirs.
fn waiting(state: &GuiState, place: &Place) -> Vec<(String, Press)> {
    let mut out = Vec::new();
    if let Place::Server(id) = place {
        let answer = state.homes.home_answer.as_ref().filter(|_| servers::row(state, id).is_some_and(|r| r.live));
        if let Some(home) = answer.filter(|a| a.plot.is_none()).and_then(|a| a.own_home.as_ref()) {
            let home = humanity_ship::home_cells::home_words(&home.id, home.number);
            out.push((tf("game.own_home", &[("home", &home)]), Press::Gear(place.clone())));
        }
    }
    if !is_in(state, place) {
        return out;
    }
    if let Some(view) = state.homes.home_view.as_ref().filter(|_| !state.home_put_away()) {
        out.extend(super::your_home::need_lines(state, view).into_iter().map(|n| (n.words, Press::HomeNeeds)));
    }
    if let Some(q) = super::hud::hud_quest(&state.player.quests) {
        out.push((tf("game.quest", &[("quest", &q.name)]), Press::Quests));
    }
    out
}

// ── The other places ──

fn small_card(ui: &mut Ui, theme: &Theme, state: &GuiState, look: &Look, place: &Place, press: &mut Option<Press>) {
    let wide = ui.available_width();
    let high = (wide / look.card_shape.max(0.5)).min(ui.ctx().content_rect().height() * look.card_tall).round();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(wide, high), Sense::hover());
    paint_picture(ui, theme, look, state, place, rect);
    ui.add_space(theme.spacing_xs);
    title(ui, theme, &name(state, place), theme.font_size_body);
    small(ui, theme, &line(state, place));
    ui.add_space(theme.spacing_xs);
    ui.horizontal_wrapped(|ui| {
        if device::has(Capability::World3d) {
            let words = if *place == Place::New { t("game.make") } else { t("game.play") };
            way_in(ui, theme, state, place, words, ButtonSize::Medium, press);
        }
        gear(ui, theme, place, press);
    });
    if let Some(said) = opens_own(state, place) {
        small(ui, theme, said);
    }
}

fn add_card(ui: &mut Ui, theme: &Theme, press: &mut Option<Press>) {
    title(ui, theme, t("game.friend"), theme.font_size_body);
    small(ui, theme, t("game.friend_line"));
    ui.add_space(theme.spacing_xs);
    if Button::secondary(t("game.add")).hint("game.add_hint").show(ui, theme) {
        *press = Some(Press::AddServer);
    }
}

// ── What a gear opens ──

fn details(ui: &mut Ui, theme: &Theme, state: &mut GuiState, place: &Place, press: &mut Option<Press>) {
    widgets::card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        title(ui, theme, &name(state, place), theme.font_size_heading);
        ui.add_space(theme.spacing_xs);
        match place {
            Place::Own(world) => {
                if let Some(h) = places::home(state, world) {
                    let kind = wyl::starts().get(&h.design).map_or(h.design.as_str(), |s| s.name.as_str());
                    fact(ui, theme, t("game.kind"), kind);
                }
                own_rules(ui, theme, state, press);
            }
            Place::New => {
                // The Dev play mode also lists the drafts for developers among the kinds of home (Start::dev).
                wyl::draw_choice(ui, theme, wyl::starts(), state.prefs.settings.play_mode.allows(crate::config::Capability::DevTools));
                ui.add_space(theme.spacing_sm);
                own_rules(ui, theme, state, press);
            }
            Place::Server(id) => {
                let Some(row) = servers::row(state, id) else { return };
                servers::details(ui, theme, state, &row);
                // Only the server the app talks to can be asked where you live on it.
                if row.live {
                    ui.add_space(theme.spacing_xs);
                    ui.separator();
                    home_here::draw(ui, theme, state);
                }
            }
        }
    });
}

/// The rules of their own worlds: one set for all of them, in Settings.
fn own_rules(ui: &mut Ui, theme: &Theme, state: &GuiState, press: &mut Option<Press>) {
    for brief in briefs(&state.prefs.settings.gameplay) {
        small(ui, theme, t_dyn(&brief));
    }
    ui.add_space(theme.spacing_xs);
    if Button::secondary(t("game.change_rules")).size(ButtonSize::Small).hint("game.change_rules_hint").show(ui, theme) {
        *press = Some(Press::Rules);
    }
}

#[cfg(test)]
#[path = "game_tests.rs"]
pub(crate) mod tests;
