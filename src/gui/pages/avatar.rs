//! AVATAR: YOU IN THE GAME (2026-12-20, docs/design/top-menu-and-game-pages.md section 10; it was
//! Play's one page from 2026-12-19, section 9).
//!
//! WHY THE NAME. The operator, 2026-12-20: "What if we do play, avatar, and home at the play area? I
//! want a few buttons, maybe 1 or 2 more but, I feel like we could do better. ... Kinda like how we
//! separate areas of concern." So Play names the realm and its button (the bottom-left corner, which
//! says the game is not real life), and this page, the first of Play's pages, is Avatar: you, what
//! you wear and carry, your skills and your quests. Your home, the Workshop (making things, this page's Crafting
//! column until 2026-12-24) and the colony are pages of their own (the names rule: GuiPage::Play, pages/play.rs, data/gui/play.ron and the website's
//! /play went with no alias). The home's things (its storage, garden, mining and vehicles) left
//! this page for Your home's Your things the same day (section 10), with its home section; the
//! game's skill sheet and abilities came here from the Profile page (pages/avatar/skills.rs), since
//! they are you in the game, not your real life.
//!
//! WHY IT HOLDS WORKING SECTIONS. The operator, looking at the Play corner's page on 2026-12-19: "How about instead of just a menu
//! we actually move all of the data onto the play page? I'm sure it'd all fit quite nicely with how
//! much optimizing we're doing. I have such a big TV that I use." So the page holds what the game's
//! pages held, as working panels rather than links to them: the Inventory, Crafting, Quests and
//! Characters pages folded in here and are gone (CLAUDE.md's no-duplicate-pages rule). It was the
//! game's hub before that (2026-11-11): the world you would enter, and a card for each game page.
//!
//! - WHO YOU ARE across the top: the characters saved on this computer to choose from, and the character picker (somebody new,
//!   and how they look: the world's showroom). Which world they go into, and the way in, are the Game page's
//!   (pages/game.rs, since 2026-12-31).
//! - THE COLUMNS under it, as data/gui/avatar.ron lays them out ([`layout`]; the Arrange button edits
//!   the same file): You (status, equipment, the pack), Quests and the fleet, and Skills. Each
//!   column scrolls on its own; a window too narrow for all of them shows one at a time, with a
//!   button for each along the top (widgets/one_pane.rs).
//!
//! OPENING AT A SECTION. What opened one of the folded pages opens Avatar at its section instead
//! (`GuiState::go_avatar_at`): I at Status, the HUD's quest line and the Mission page's Get oriented
//! at Quests. (A stored chest and an asteroid on the map open the Home page at its Your things since
//! 2026-12-20: `GuiState::go_your_home_at`.) With the columns one at a time, that section's column
//! is the one shown; side by side, its column scrolls to it.
//!
//! COST: the sections read what GuiState holds. The characters come from the saves folder,
//! read once (the first time Avatar draws; the Game page and the character picker read it themselves), never every frame.
//!
//! THE WEBSITE: no game runs in a browser. The website's Avatar page (web/pages/avatar.html,
//! avatar-app.js) is an example of this one, read only (2026-12-19): the same columns from avatar.ron and
//! the same sections, filled with what a new character of the default start sees, from
//! data/game_example.json (scripts/gen-game-example.js writes it from the game's data; the sections
//! are drawn by web/shared/game-example.js, which the website's Your home shares), and its columns
//! stand side by side the way `across` stands these.
//! docs/design/top-menu-and-game-pages.md sections 9 and 10.

use egui::{Frame, RichText};
use humanity_core::i18n::{t, t_dyn, tf};

use crate::gui::pages::game::places;
use crate::gui::pages::{inventory, quests};
use crate::gui::theme::Theme;
use crate::gui::widgets::tint_section::{self, Tint};
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;

pub(crate) mod gear;
pub mod layout;
pub mod picture;
pub mod skills;

/// The colour of what is about the world: the Play category's own is purple, so magenta stands for it.
pub const WORLD_TINT: Tint = Tint::Magenta;

/// The one-pane picker's memory, for a window too narrow for the columns.
const PANES_PAGE: &str = "avatar";

/// What the page was asked to do this frame, done once its panel is drawn.
#[derive(Debug, Clone, PartialEq)]
enum Press {
    /// The character picker.
    Pick,
    /// Choose the character saved in this home (`LauncherHome::world`): Continue goes in as them.
    Choose(String),
    /// Edit look, under the picture of you.
    Look,
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // The characters saved on this computer, read once (the character picker resets the flag each
    // time it opens and reads the folder itself).
    if !state.player.launcher_homes_loaded {
        places::load_homes(state);
    }
    inventory::before(state);
    let lay = layout::layout();
    let shown = lay.shown();
    let focus = state.shell.avatar_focus.take();
    // As many columns side by side as the window has room for at the file's least width; those
    // that do not fit stand under the first ones, in order (`across`). So his TV at 2560 and a
    // window or wall screen 1280 wide show all three, and a 900 window two, Skills under You.
    // Where not even two fit (a phone held upright), one at a time across the whole width, with a
    // button for each column along the top.
    let across = across(ctx.content_rect().width(), lay.column_width, shown.len());
    let one = if across >= 2 {
        None
    } else {
        let keys: Vec<(&str, &str)> = shown.iter().map(|c| (c.title.as_str(), c.hint.as_str())).collect();
        let widths = vec![lay.column_width; shown.len()];
        if let Some(c) = focus.and_then(|f| lay.column_of(f)) {
            widgets::one_pane::show_pane(ctx, PANES_PAGE, c);
        }
        widgets::one_pane::chosen_keys(ctx, theme, PANES_PAGE, &keys, &widths, 0)
    };
    let mut acts = inventory::Acts::default();
    let mut press: Option<Press> = None;
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
        .show(root, |ui| {
            let trees = title_row(ui, theme, state);
            ui.add_space(theme.spacing_xs);
            who(ui, theme, state, &mut press);
            ui.add_space(theme.spacing_sm);
            if ui.data(|d| d.get_temp::<bool>(arrange_id())).unwrap_or(false) {
                arrange_panel(ui, theme, &lay);
                ui.add_space(theme.spacing_sm);
            }
            match one {
                Some(i) => column(ui, theme, state, i, &[shown[i]], false, trees, focus, &mut acts, &mut press),
                None => {
                    let across = across.clamp(1, shown.len().max(1));
                    ui.columns(across, |cols| {
                        for (slot, ui) in cols.iter_mut().enumerate() {
                            // This slot's columns: the slot's own, then each one `across` further on.
                            let mine: Vec<&layout::Column> = shown.iter().skip(slot).step_by(across).copied().collect();
                            column(ui, theme, state, slot, &mine, true, trees, focus, &mut acts, &mut press);
                        }
                    });
                }
            }
        }));
    inventory::after(ctx, theme, state, acts);
    quests::chain_window(ctx, theme, state);
    match press {
        Some(Press::Pick) => enter_world(state, true),
        Some(Press::Choose(world)) => places::choose(state, &world),
        // With nobody in a world yet there is nobody to edit: the character picker, which has its own Edit look.
        Some(Press::Look) if state.player.portrait.in_world => state.player.portrait.edit_look = true,
        Some(Press::Look) => enter_world(state, true),
        None => {}
    }
}

/// The page's name, then one control set for every section and tree in the columns (operator
/// 2026-06-08: Collapse all, Expand all, Start collapsed), Arrange, and Creative mode where the play
/// mode allows it. Drawn before the columns so a press reaches them this frame.
fn title_row(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) -> inventory::Trees {
    let mut force: Option<bool> = None;
    // Wrapped: the buttons are wider than a phone held upright.
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("nav.avatar")).size(theme.font_size_title).color(theme.text_primary())).hint("nav.avatar_hint");
        widgets::row_gap(ui, theme.spacing_md);
        if widgets::Button::secondary(t("avatar.collapse_all")).hint("avatar.collapse_all_hint").show(ui, theme) {
            force = Some(false);
        }
        if widgets::Button::secondary(t("avatar.expand_all")).hint("avatar.expand_all_hint").show(ui, theme) {
            force = Some(true);
        }
        // Start collapsed as a bordered button: the whole area is clickable, and .active() draws
        // the ON state like a pressed button.
        if widgets::Button::new(t("avatar.start_collapsed")).hint("avatar.start_collapsed_hint").active(state.homes.trees_start_collapsed).show(ui, theme) {
            state.homes.trees_start_collapsed = !state.homes.trees_start_collapsed;
            force = Some(!state.homes.trees_start_collapsed);
        }
        // Arrange: which column each section stands in (layout.rs), the same choices as
        // data/gui/avatar.ron in Notepad.
        let open = ui.data(|d| d.get_temp::<bool>(arrange_id())).unwrap_or(false);
        let words = if open { t("avatar.arrange_done") } else { t("avatar.arrange") };
        if widgets::Button::secondary(words).hint("avatar.arrange_hint").show(ui, theme) {
            ui.data_mut(|d| d.insert_temp(arrange_id(), !open));
        }
        // Creative or survival. The PLAY MODE owns this flag (task #50): Normal pins it off (the
        // per-frame bridge in lib.rs enforces it, so no switch is shown), while Creative and Dev set
        // it on but keep the switch live, so using things up can be tested without leaving the mode.
        if state.prefs.settings.play_mode.allows(crate::config::Capability::FreeResources) {
            widgets::row_gap(ui, theme.spacing_md);
            widgets::with_hint(ui, "avatar.creative_hint", |ui| widgets::toggle_beside(ui, theme, t("avatar.creative"), &mut state.player.creative_mode));
        }
    });
    let words = if !state.prefs.settings.play_mode.allows(crate::config::Capability::FreeResources) {
        t("avatar.survival_normal")
    } else if state.player.creative_mode {
        t("avatar.creative_on")
    } else {
        t("avatar.creative_off")
    };
    ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
    inventory::Trees { force, default_open: !state.homes.trees_start_collapsed }
}

/// Who they are: the characters saved on this computer, the one Continue goes in as marked, and the character picker.
fn who(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, press: &mut Option<Press>) {
    use humanity_core::platform::device::{self, Capability};
    tint_section::frame(ui, theme, WORLD_TINT, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("avatar.characters")).size(theme.font_size_body).color(theme.text_secondary()));
            let chosen = state.player.launcher_last_character.as_str();
            for h in &state.player.launcher_homes {
                // The character's name, and the home they live in when it is called something else.
                let name = h.character.trim();
                let words = if name.is_empty() || name == h.world { h.world.clone() } else { tf("avatar.character_in", &[("character", &name), ("home", &h.world)]) };
                if ui.selectable_label(chosen == h.world, words).hint("avatar.character_hint").clicked() {
                    *press = Some(Press::Choose(h.world.clone()));
                }
            }
            if state.player.launcher_homes_loaded && state.player.launcher_homes.is_empty() {
                ui.label(RichText::new(t("avatar.characters_none")).size(theme.font_size_small).color(theme.text_muted()));
            }
            // A phone has no 3D world yet (Android rung A1), and the picker stands in it.
            if device::has(Capability::World3d) && widgets::Button::secondary(t("avatar.choose")).hint("avatar.choose_hint").show(ui, theme) {
                *press = Some(Press::Pick);
            }
        });
    });
}

/// Whether the Arrange panel is open: kept in egui's memory while the app runs, not saved.
fn arrange_id() -> egui::Id {
    egui::Id::unique("avatar_arrange_open")
}

/// The Arrange panel in a card: the sections and their columns ([`layout::arrange`]); a change is
/// saved to the layout file at once, and a save that fails says why.
fn arrange_panel(ui: &mut egui::Ui, theme: &Theme, lay: &layout::Layout) {
    let err_id = egui::Id::unique("avatar_arrange_error");
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("avatar.arrange_title")).size(theme.font_size_heading).strong().color(theme.text_primary()));
        if let Some(next) = layout::arrange(ui, theme, lay) {
            let result = layout::save(&humanity_core::storage::data_dir(), &next);
            ui.data_mut(|d| match result {
                Ok(()) => d.remove::<String>(err_id),
                Err(e) => {
                    d.insert_temp(err_id, e);
                }
            });
        }
        if let Some(e) = ui.data(|d| d.get_temp::<String>(err_id)) {
            widgets::alert(ui, theme, widgets::AlertKind::Error, &tf("avatar.arrange_failed", &[("why", &e)]));
        }
    });
}

/// How many columns stand side by side in a window `room` points wide, each at least `least`:
/// as many as fit, at most `count` (pure, for the tests). Under two, the page shows one at a time.
pub fn across(room: f32, least: f32, count: usize) -> usize {
    if least <= 0.0 {
        return count;
    }
    ((room / least).floor().max(0.0) as usize).min(count)
}

/// One place across the page, scrolling on its own: each of its columns' headings (where the columns
/// stand side by side) over that column's sections, the first column's under the second's where
/// the window has no room for both side by side; scrolled to the section Avatar was opened at, when
/// it holds that one.
#[allow(clippy::too_many_arguments)]
fn column(
    ui: &mut egui::Ui,
    theme: &Theme,
    state: &mut GuiState,
    i: usize,
    cols: &[&layout::Column],
    heading: bool,
    trees: inventory::Trees,
    focus: Option<&str>,
    acts: &mut inventory::Acts,
    press: &mut Option<Press>,
) {
    egui::ScrollArea::vertical().id_salt(("avatar_column", i)).auto_shrink([false, false]).show(ui, |ui| {
        for (n, col) in cols.iter().enumerate() {
            if heading {
                if n > 0 {
                    ui.add_space(theme.spacing_md);
                }
                ui.label(RichText::new(t_dyn(&col.title)).size(theme.font_size_heading).strong().color(theme.text_primary())).hint_dyn(&col.hint);
                ui.add_space(theme.spacing_xs);
            }
            let mut sections = col.sections.iter().peekable();
            while let Some(s) = sections.next() {
                let room = ui.available_width();
                // The picture of you, with the section after it beside it where both fit.
                let beside = picture::beside(room, theme.spacing_sm).filter(|_| s == "picture").and_then(|wide| Some((wide, sections.next_if(|_| true)?)));
                if focus == Some(s.as_str()) || beside.is_some_and(|(_, next)| focus == Some(next.as_str())) {
                    let at = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(room, 1.0));
                    ui.scroll_to_rect(at, Some(egui::Align::Min));
                }
                let Some((wide, next)) = beside else {
                    section(ui, theme, state, s, trees, acts, press);
                    continue;
                };
                let at = ui.cursor().min;
                let mut high: f32 = 0.0;
                for (id, from, across) in [(s, 0.0, wide), (next, wide + theme.spacing_sm, room - wide - theme.spacing_sm)] {
                    let place = egui::Rect::from_min_max(at + egui::vec2(from, 0.0), egui::pos2(at.x + from + across, ui.max_rect().bottom().max(at.y)));
                    // The picture first: the section beside it is as high as the picture and its button, or higher.
                    let as_high = egui::UiStackInfo::default().with_tag_value(tint_section::AT_LEAST, high - theme.spacing_sm);
                    let mut ui = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(place).layout(egui::Layout::top_down(egui::Align::Min)).ui_stack_info(as_high));
                    section(&mut ui, theme, state, id, trees, acts, press);
                    high = high.max(ui.min_rect().height());
                }
                ui.advance_cursor_after_rect(egui::Rect::from_min_size(at, egui::vec2(room, high)));
            }
        }
    });
}

/// One section by its id in the layout file (layout.rs `SECTIONS`): the quests here, the
/// inventory's in pages/inventory.rs.
#[allow(clippy::too_many_arguments)]
fn section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, id: &str, trees: inventory::Trees, acts: &mut inventory::Acts, press: &mut Option<Press>) {
    match id {
        "picture" => {
            // Alone in the column (a phone held upright): in its middle, and half as wide at the most.
            let room = ui.available_width();
            let alone = picture::beside(room, 0.0).is_none() && room > picture::ALONE * 1.5;
            let wide = if alone { picture::ALONE } else { room.min(picture::WIDEST) };
            let pressed = if alone {
                ui.vertical_centered(|ui| picture::section(ui, theme, state, wide)).inner
            } else {
                picture::section(ui, theme, state, wide)
            };
            if pressed {
                *press = Some(Press::Look);
            }
            ui.add_space(theme.spacing_sm);
        }
        "quests" => {
            quests::section(ui, theme, state, trees.force);
            ui.add_space(theme.spacing_sm);
        }
        "skills" => {
            skills::section(ui, theme, state, trees.force);
            ui.add_space(theme.spacing_sm);
        }
        // The layout file refuses an id no section has (layout.rs `parse`), so this is the rest.
        _ => {
            inventory::section(ui, theme, state, id, trees, acts);
        }
    }
}

/// Go into the world: with the character and world chosen here or played last, or through the
/// character picker when none is recorded or `picker` asks for it. One function for every way in from
/// the pages: the Game page's buttons, the Escape menu's, and the corner's door.
///
/// Entering the world is not a step of the history (docs/design/navigation.md section 11): the
/// history stays on the page left, so Escape in the world returns to it and Back after that goes
/// to the page before it (gui/history.rs `enter_world`).
pub fn enter_world(state: &mut GuiState, picker: bool) {
    state.player.launcher_new_character = false;
    // apply_last_pairing restores the selection, asks for the character load, and sets solo or
    // shared from the world kind; with nothing recorded the picker opens instead (the showroom is
    // opened by lib.rs's per-frame handler when launcher_open_select is set).
    if picker || !state.apply_last_pairing() {
        state.player.launcher_open_select = true;
        state.player.launcher_homes_loaded = false; // rescan the saves
    }
    state.enter_world();
}

#[cfg(test)]
#[path = "avatar_tests.rs"]
mod tests;
