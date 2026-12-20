//! PLAY: THE GAME IN ONE PAGE (2026-12-19, docs/design/top-menu-and-game-pages.md section 9).
//!
//! WHY. The operator, looking at the Play corner's page that day: "How about instead of just a menu
//! we actually move all of the data onto the play page? I'm sure it'd all fit quite nicely with how
//! much optimizing we're doing. I have such a big TV that I use." So Play holds what the game's
//! pages held, as working panels rather than links to them: the Inventory, Crafting, Quests and
//! Characters pages folded in here and are gone (CLAUDE.md's no-duplicate-pages rule). It was the
//! game's hub before that (2026-11-11): the world you would enter, and a card for each game page.
//!
//! - THE BANNER across the top: the world Enter the world goes into and who goes in, the characters
//!   saved on this computer to choose from (Characters' job), the full character picker (a new
//!   character, a server, a home, how the character looks: the world's showroom), and Enter the
//!   world (a click, or Enter while it has the keyboard). Play never goes into the world by itself.
//! - THE COLUMNS under it, as data/gui/play.ron lays them out ([`layout`]; the Arrange button edits
//!   the same file): You (status, equipment, the pack), Your home (how it stands, its storage, the
//!   garden, the mining drones, the vehicles), Quests and the fleet, and Crafting. Each column
//!   scrolls on its own; a window too narrow for all of them shows one at a time, with a button for
//!   each along the top (widgets/one_pane.rs).
//!
//! YOUR HOME KEEPS ITS OWN PAGE. Its section here is the home's top line, its status band and the
//! jobs that need you in the world, drawn by Your home's own functions (`your_home::section`); a
//! click on a tile or a job opens Your home at that part. The rest of that dashboard (the crops
//! machine by machine, the power chart and the graphs over time, the machines' controls) needs the
//! whole width of the operator's 2560-point screen: in one of four columns the crops alone stack
//! several screens deep.
//!
//! OPENING AT A SECTION. What opened one of the folded pages opens Play at its section instead
//! (`GuiState::go_play_at`): I and a stored chest at Status, the HUD's quest line and the Mission
//! page's Get oriented at Quests, an asteroid on the map at Mining. With the columns one at a time,
//! that section's column is the one shown; side by side, its column scrolls to it.
//!
//! COST: the sections read what GuiState holds. The banner's characters come from the saves folder,
//! read once (the first time Play draws, and again after the character picker has opened, which
//! reads it itself), never every frame.
//!
//! THE WEBSITE: no game runs in a browser. The website's Play page (web/pages/play.html,
//! play-app.js) is an example of this one, read only (2026-12-19): the same columns from play.ron and
//! the same sections, filled with what a new character of the default start sees, from
//! data/play_example.json (scripts/gen-play-example.js writes it from the game's data), and its
//! columns stand side by side the way `across` stands these. Its banner's button is the download.
//! docs/design/top-menu-and-game-pages.md section 9.

use egui::{Frame, RichText};
use humanity_core::i18n::{t, t_dyn, tf};

use crate::gui::pages::{inventory, quests, your_home};
use crate::gui::theme::Theme;
use crate::gui::widgets::tint_section::{self, Tint};
use crate::gui::widgets::{self, Hint};
use crate::gui::{GuiPage, GuiState};

pub mod layout;

/// The banner's colour: the Play category's own is purple, so magenta stands for it.
pub const WORLD_TINT: Tint = Tint::Magenta;

/// The one-pane picker's memory, for a window too narrow for the columns.
const PANES_PAGE: &str = "play";

/// What the page was asked to do this frame, done once its panel is drawn.
#[derive(Debug, Clone, PartialEq)]
enum Press {
    /// Go into the world: with the chosen pairing, or through the character picker (`picker`).
    Enter { picker: bool },
    /// Choose the character saved in this home (`LauncherHome::world`) for Enter the world.
    Choose(String),
    /// Open the Your home page (a tile, a job or its button in the home section).
    YourHome,
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // The characters saved on this computer, read once (the character picker resets the flag each
    // time it opens and reads the folder itself).
    if !state.player.launcher_homes_loaded {
        super::showroom::load_homes(state);
    }
    inventory::before(state);
    let lay = layout::layout();
    let shown = lay.shown();
    let focus = state.shell.play_focus.take();
    // As many columns side by side as the window has room for at the file's least width; those
    // that do not fit stand under the first ones, in order (`across`). So his TV at 2560 shows all
    // four, and a window or wall screen 1280 wide shows three, Crafting under You. Where not even
    // two fit (a phone held upright), one at a time across the whole width, with a button for each
    // column along the top.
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
            banner(ui, theme, state, &mut press);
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
        Some(Press::Enter { picker }) => enter_world(state, picker),
        Some(Press::Choose(world)) => choose(state, &world),
        Some(Press::YourHome) => state.go(GuiPage::YourHome, crate::gui::How::From),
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
        ui.label(RichText::new(t("nav.play")).size(theme.font_size_title).color(theme.text_primary()));
        ui.add_space(theme.spacing_md);
        if widgets::Button::secondary(t("play.collapse_all")).hint("play.collapse_all_hint").show(ui, theme) {
            force = Some(false);
        }
        if widgets::Button::secondary(t("play.expand_all")).hint("play.expand_all_hint").show(ui, theme) {
            force = Some(true);
        }
        // Start collapsed as a bordered button: the whole area is clickable, and .active() draws
        // the ON state like a pressed button.
        if widgets::Button::new(t("play.start_collapsed")).hint("play.start_collapsed_hint").active(state.homes.trees_start_collapsed).show(ui, theme) {
            state.homes.trees_start_collapsed = !state.homes.trees_start_collapsed;
            force = Some(!state.homes.trees_start_collapsed);
        }
        // Arrange: which column each section stands in (layout.rs), the same choices as
        // data/gui/play.ron in Notepad.
        let open = ui.data(|d| d.get_temp::<bool>(arrange_id())).unwrap_or(false);
        let words = if open { t("play.arrange_done") } else { t("play.arrange") };
        if widgets::Button::secondary(words).hint("play.arrange_hint").show(ui, theme) {
            ui.data_mut(|d| d.insert_temp(arrange_id(), !open));
        }
        // Creative or survival. The PLAY MODE owns this flag (task #50): Normal pins it off (the
        // per-frame bridge in lib.rs enforces it, so no switch is shown), while Creative and Dev set
        // it on but keep the switch live, so using things up can be tested without leaving the mode.
        if state.prefs.settings.play_mode.allows(crate::config::Capability::FreeResources) {
            ui.add_space(theme.spacing_md);
            widgets::with_hint(ui, "play.creative_hint", |ui| widgets::toggle(ui, theme, t("play.creative"), &mut state.player.creative_mode));
        }
    });
    let words = if !state.prefs.settings.play_mode.allows(crate::config::Capability::FreeResources) {
        t("play.survival_normal")
    } else if state.player.creative_mode {
        t("play.creative_on")
    } else {
        t("play.creative_off")
    };
    ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
    inventory::Trees { force, default_open: !state.homes.trees_start_collapsed }
}

/// The banner: the world Enter the world goes into and who goes in, the characters saved on this
/// computer, the full character picker, and Enter the world.
fn banner(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, press: &mut Option<Press>) {
    use humanity_core::platform::device::{self, Capability};
    tint_section::show(ui, theme, WORLD_TINT, t("play.world"), |ui| {
        ui.label(RichText::new(next_pairing(state)).size(theme.font_size_body).color(theme.text_primary()));
        ui.add_space(theme.spacing_xs);
        // A phone has no 3D world yet (Android rung A1): the buttons' place says why, what it needs
        // and what works instead (CLAUDE.md's hardware-notice rule).
        if !device::has(Capability::World3d) {
            widgets::alert(ui, theme, widgets::AlertKind::Info, &t(device::notice_key(Capability::World3d)));
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if widgets::Button::primary(t("play.enter")).hint("play.enter_hint").show(ui, theme) {
                *press = Some(Press::Enter { picker: false });
            }
            ui.add_space(theme.spacing_md);
            ui.label(RichText::new(t("play.characters")).size(theme.font_size_body).color(theme.text_secondary()));
            let chosen = state.player.launcher_last_world.strip_prefix("home:");
            for h in &state.player.launcher_homes {
                // The character's name, and the home they live in when it is called something else.
                let name = h.character.trim();
                let words = if name.is_empty() || name == h.world { h.world.clone() } else { tf("play.character_in", &[("character", &name), ("home", &h.world)]) };
                if ui.selectable_label(chosen == Some(h.world.as_str()), words).hint("play.character_hint").clicked() {
                    *press = Some(Press::Choose(h.world.clone()));
                }
            }
            if state.player.launcher_homes_loaded && state.player.launcher_homes.is_empty() {
                ui.label(RichText::new(t("play.characters_none")).size(theme.font_size_small).color(theme.text_muted()));
            }
            if widgets::Button::secondary(t("play.choose")).hint("play.choose_hint").show(ui, theme) {
                *press = Some(Press::Enter { picker: true });
            }
        });
    });
}

/// Whether the Arrange panel is open: kept in egui's memory while the app runs, not saved.
fn arrange_id() -> egui::Id {
    egui::Id::unique("play_arrange_open")
}

/// The Arrange panel in a card: the sections and their columns ([`layout::arrange`]); a change is
/// saved to the layout file at once, and a save that fails says why.
fn arrange_panel(ui: &mut egui::Ui, theme: &Theme, lay: &layout::Layout) {
    let err_id = egui::Id::unique("play_arrange_error");
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("play.arrange_title")).size(theme.font_size_heading).strong().color(theme.text_primary()));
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
            widgets::alert(ui, theme, widgets::AlertKind::Error, &tf("play.arrange_failed", &[("why", &e)]));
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
/// the window has no room for both side by side; scrolled to the section Play was opened at, when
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
    egui::ScrollArea::vertical().id_salt(("play_column", i)).auto_shrink([false, false]).show(ui, |ui| {
        for (n, col) in cols.iter().enumerate() {
            if heading {
                if n > 0 {
                    ui.add_space(theme.spacing_md);
                }
                ui.label(RichText::new(t_dyn(&col.title)).size(theme.font_size_heading).strong().color(theme.text_primary())).hint_dyn(&col.hint);
                ui.add_space(theme.spacing_xs);
            }
            for s in &col.sections {
                if focus == Some(s.as_str()) {
                    let at = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), 1.0));
                    ui.scroll_to_rect(at, Some(egui::Align::Min));
                }
                section(ui, theme, state, s, trees, acts, press);
            }
        }
    });
}

/// One section by its id in the layout file (layout.rs `SECTIONS`): Your home's and the quests here,
/// the inventory's in pages/inventory.rs.
fn section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, id: &str, trees: inventory::Trees, acts: &mut inventory::Acts, press: &mut Option<Press>) {
    match id {
        "home" => {
            if your_home::section(ui, theme, state, trees.force) {
                *press = Some(Press::YourHome);
            }
            ui.add_space(theme.spacing_sm);
        }
        "quests" => {
            quests::section(ui, theme, state, trees.force);
            ui.add_space(theme.spacing_sm);
        }
        // The layout file refuses an id no section has (layout.rs `parse`), so this is the rest.
        _ => {
            inventory::section(ui, theme, state, id, trees, acts);
        }
    }
}

/// Who Enter the world goes in as and where, in words: the pairing chosen on this page or entered
/// last.
pub fn next_pairing(state: &GuiState) -> String {
    let last = state.player.launcher_last_world.as_str();
    let world = if let Some(home) = last.strip_prefix("home:") {
        // "home:" with no name is the fresh homestead, a real pairing (GuiState::record_pairing).
        if home.is_empty() { t("play.world_home").to_string() } else { home.to_string() }
    } else if let Some(id) = last.strip_prefix("server:").filter(|id| !id.is_empty()) {
        if id == crate::gui::pages::showroom::CONNECTED_SERVER_ID { t("play.world_server").to_string() } else { id.to_string() }
    } else {
        return t("play.none").to_string();
    };
    let who = character_of(state, &state.player.launcher_last_character);
    if who.is_empty() {
        tf("play.next_no_character", &[("world", &world)])
    } else {
        tf("play.next", &[("character", &who), ("world", &world)])
    }
}

/// The name of the character saved in home `world` (a character is its save until the
/// character/world split, so the pairing names it by its home); the home's name while the saves
/// have not been read, or when the save has no character name.
fn character_of(state: &GuiState, world: &str) -> String {
    match state.player.launcher_homes.iter().find(|h| h.world == world) {
        Some(h) if !h.character.trim().is_empty() => h.character.clone(),
        _ => world.to_string(),
    }
}

/// Choose the character saved in home `world` for Enter the world: it goes in as them, in that
/// home. Remembered the way an Enter is (the picker preselects it next time too), and written to
/// the settings file when the world is entered.
fn choose(state: &mut GuiState, world: &str) {
    state.player.launcher_last_world = format!("home:{world}");
    state.player.launcher_last_character = world.to_string();
}

/// Go into the world: with the character and world chosen here or played last, or through the
/// character picker when none is recorded or `picker` asks for it (the banner's Choose who and
/// where). One function for every way in from the pages: the banner's two buttons, the Escape
/// menu's, and the corner's door.
///
/// Entering the world is not a step of the history (docs/design/navigation.md section 11): the
/// history stays on the page left, so Escape in the world returns to it and Back after that goes
/// to the page before it (gui/history.rs `enter_world`).
pub fn enter_world(state: &mut GuiState, picker: bool) {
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
#[path = "play_tests.rs"]
mod tests;
