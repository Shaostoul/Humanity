//! The character picker and the look editor: one stage with your character turning on it, in three modes:
//!   0 = the picker: WHO you go in as (a column on the left), and one Enter bar along the bottom that says who goes where.
//!   1 = the look editor: a mirror in the world, and the picker's "Edit look" (whose Done returns to the picker, not the world).
//!   2 = the wardrobe: what you wear in each place, "Done". A home's wardrobe opens it, and so does the tab beside the look
//!       editor's, wherever that was opened from (2026-12-29).
//! It only edits `gui_state` (the look, the clothes, the backdrop, who is picked, the confirm); the main loop applies it to the
//! figure, the camera, the backdrop and the save. Design: docs/design/play-characters.md.
//!
//! WHERE YOU PLAY IS THE GAME PAGE'S (pages/game.rs, since 2026-12-31): your own worlds, the servers and the kinds of home stood
//! in a second column here until then. The picker goes into the world that page or the last Enter chose. A character lives in
//! the save of their home, so picking one picks that home with them, unless a server is chosen: anybody may visit one.
//!
//! THE LAYOUT: the column is a share of the window (`who_width`), and the character stands in the middle of the stage, not of
//! the window: lib.rs shifts the camera's lens by `stage_shift`. Every word comes from data/i18n/en.json (`characters.*`).

use egui::{Context, RichText, ScrollArea};
use humanity_core::i18n::{t, tf};

use crate::gui::pages::game::{places, servers};
use crate::gui::pages::where_you_live as wyl;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::{GuiState, LauncherWhere};

mod faces;
mod rows;
mod typed;

// Wardrobe slots come from data/inventory/equipment_slots.json (v0.942
// infinite-of-x: was a hardcoded array duplicating that registry). The
// Avatar page and this wardrobe now share the one slot list via
// gui_state.equipment_slots (id, label), loaded at startup.

// ── The layout's measures (2026-11-02) ───────────────────────────────────────────────────────────

/// The WHO column's share of the window's width, and the narrowest and widest it is laid out at:
/// at the operator's 2000 points it is 400, wide enough that its hint reads in two lines, and at
/// his window's real 2560 it is 512 (the widest, 520, is reached only past 2600 points).
pub const WHO_SHARE: f32 = 0.20;
const WHO_MIN: f32 = 260.0;
const WHO_MAX: f32 = 520.0;
/// The most of the window either column takes: the stage keeps the rest, at least a quarter, so that on a very small window the
/// column gives up its share before the character disappears behind it.
const COLUMN_AT_MOST: f32 = 0.75;
/// The look editor's one column: its share of the window's width, between the narrowest its rows fit and the widest
/// that helps them, points.
const EDITOR_SHARE: f32 = 0.32;
const EDITOR_MIN: f32 = 380.0;
const EDITOR_MAX: f32 = 520.0;
/// The room kept at the WHO column's foot for the Name field and Edit look, under the list of
/// characters (which scrolls on its own when there are more than fit above it).
const WHO_FOOT: f32 = 110.0;

/// The WHO column's width for a window `screen_w` points wide.
pub fn who_width(screen_w: f32) -> f32 {
    (screen_w * WHO_SHARE).clamp(WHO_MIN, WHO_MAX).min((screen_w * COLUMN_AT_MOST).max(1.0))
}

/// Where the parts were drawn on the last frame: the screen, the picker's WHO column, and the look editor's column on the right
/// (each a rectangle with no width where it is not drawn). The layout tests read it (showroom_tests.rs), and lib.rs centres the
/// character in the stage between them (`stage_shift`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub screen: egui::Rect,
    pub who: egui::Rect,
    pub editor: egui::Rect,
}

impl Default for Drawn {
    fn default() -> Self {
        Self { screen: egui::Rect::NOTHING, who: egui::Rect::NOTHING, editor: egui::Rect::NOTHING }
    }
}

thread_local! {
    /// The picker's last frame (`Drawn`).
    static DRAWN: std::cell::Cell<Drawn> = std::cell::Cell::new(Drawn::default());
}

/// Where the picker's parts were drawn on its last frame.
pub fn drawn() -> Drawn {
    DRAWN.with(|d| d.get())
}

/// How far the middle of the stage (what the column leaves of the window) is from the middle of the window, as
/// a share of half the window's width: the camera's lens shift that stands the character in the
/// middle of the stage (lib.rs, `Camera::lens_shift_x`). 0 before anything is drawn.
pub fn stage_shift() -> f32 {
    shift_for(&drawn())
}

/// [`stage_shift`] for a given frame.
pub fn shift_for(d: &Drawn) -> f32 {
    let w = d.screen.width();
    if !(w > 1.0) {
        return 0.0;
    }
    let left = if d.who.is_positive() { d.who.right() } else { d.screen.left() };
    let right = if d.editor.is_positive() { d.editor.left() } else { d.screen.right() };
    (((left + right) * 0.5 - d.screen.center().x) / (w * 0.5)).clamp(-1.0, 1.0)
}

pub fn draw(ctx: &Context, theme: &Theme, state: &mut GuiState) {
    if state.build.showroom_mode == 0 {
        draw_picker(ctx, theme, state);
    } else {
        draw_editor(ctx, theme, state);
    }
    // (No CentralPanel: the 3D avatar renders in the room the column leaves.)
}

// ─────────────────────────────────────────────────────────────────────────
// Mode 0: the picker (WHO / one Enter)
// ─────────────────────────────────────────────────────────────────────────

/// The pairing the bottom bar states and the Enter button commits.
struct Pairing {
    /// Display name of the WHO half.
    who: String,
    /// Display name of the WHERE half.
    world: String,
    /// True for a server world (shared), false for a local home (solo).
    shared: bool,
    /// Why this pairing cannot be entered yet, stated in the open. None = go.
    blocked: Option<String>,
}

fn draw_picker(ctx: &Context, theme: &Theme, state: &mut GuiState) {
    // Rescan the saves once per opening; the openers clear the flag.
    if !state.player.launcher_homes_loaded {
        places::load_homes(state);
    }
    // The Game page's "Make it" opens it on somebody new.
    if std::mem::take(&mut state.player.launcher_new_character) {
        state.player.launcher_where_kind = LauncherWhere::Home;
        new_character(state);
    }

    let pair = pairing(state);
    let how = if pair.shared { t("characters.shared") } else { t("characters.solo") };
    let sentence = tf("characters.enter_as", &[("who", &pair.who), ("world", &pair.world), ("how", &how)]);

    // The Enter bar is shown FIRST on purpose: egui panels claim space in the
    // order they are added, so a bottom panel added after the two side columns
    // would only span the gap between them instead of the window.
    ctx.root_ui(|root| egui::Panel::bottom("showroom_enter_bar").show(root, |ui| {
        ui.add_space(theme.spacing_sm);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(&sentence)
                    .size(theme.font_size_body)
                    .strong()
                    .color(theme.text_primary()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::Button::primary(t("characters.enter"))
                    .disabled(pair.blocked.is_some())
                    .hint("characters.enter_hint")
                    .show(ui, theme)
                {
                    remember_new_home(state);
                    state.build.showroom_confirm = true;
                }
            });
        });
        // A disabled Enter always says WHY, on screen, not in a tooltip nobody
        // hovers (play-characters.md: honest disabled states, never hidden).
        if let Some(reason) = &pair.blocked {
            ui.label(
                RichText::new(reason)
                    .size(theme.font_size_small)
                    .color(theme.warning()),
            );
        }
        ui.add_space(theme.spacing_sm);
    }));

    let who_w = who_width(ctx.content_rect().width());

    // ── WHO: the characters you can be ──
    let who_rect = ctx.root_ui(|root| egui::Panel::left("showroom_select")
        .resizable(false)
        .exact_size(who_w)
        .show(root, |ui| {
            ui.add_space(theme.spacing_md);
            // A visible Back returns to the menu without entering the world --
            // the nav bar is hidden here, so Esc alone is not discoverable.
            // (v0.476.1)
            if widgets::Button::secondary(t("characters.back"))
                .hint("characters.back_hint")
                .show(ui, theme)
            {
                state.build.showroom_cancel = true;
            }
            ui.add_space(theme.spacing_sm);
            ui.label(
                RichText::new(t("characters.who"))
                    .size(theme.font_size_heading)
                    .strong()
                    .color(theme.text_primary()),
            );
            draw_who_column(ui, theme, state);
        }))
        .response
        .rect;

    DRAWN.with(|d| d.set(Drawn { screen: ctx.content_rect(), who: who_rect, editor: egui::Rect::NOTHING }));
}

/// Somebody new: no home yet, a name to change, and a face from the wall of faces, somebody else each time, not the last one you
/// previewed: nobody is the default person. (Before the character data loads, the plain one.)
fn new_character(state: &mut GuiState) {
    state.player.launcher_who.clear();
    state.player.launcher_selected_world.clear();
    state.player.character_name = t("characters.default_name").to_string();
    state.player.appearance = state.player.characters.faces.as_ref().and_then(|f| f.anybody(faces::fresh_seed())).unwrap_or_default();
    state.player.outfit = Default::default();
    state.player.appearance_dirty = true;
    state.player.outfit_dirty = true;
}

/// WHO column: the hint, then one card per local character (its name, and the home it lives in)
/// and "+ New character", in a list that scrolls on its own when there are more than fit, then
/// the inline Name field and the door to the appearance editor at the column's foot. A character
/// IS its save file until the character/world split, so a card is keyed by the name of the home
/// it lives in (docs/design/character-and-save-custody.md).
fn draw_who_column(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let homes = state.player.launcher_homes.clone();
    let who = state.player.launcher_who.clone();
    let live_name = display_name(&state.player.character_name);

    // Deferred so the card closures never mutate state while it is snapshotted.
    let mut pick: Option<String> = None;
    let mut somebody_new = false;
    let mut edit_look = false;

    hint(ui, theme, t("characters.who_hint"));
    ui.add_space(theme.spacing_sm);

    // The characters: as many as there are (infinite of X), in a list of their own that scrolls,
    // so the Name field and Edit look stay in view however many there are.
    let list_h = (ui.available_height() - WHO_FOOT).max(theme.font_size_body * 4.0);
    let list = ScrollArea::vertical().id_salt("showroom_who_list").max_height(list_h).auto_shrink([false, true]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = theme.spacing_sm;
        for home in &homes {
            let is_sel = who == home.world;
            // The selected card reads the LIVE name buffer, so an inline rename
            // shows up in the list as you type it.
            let name = if is_sel { live_name.clone() } else { display_name(&home.character) };
            let lives = tf("characters.lives_in", &[("home", &home.world)]);
            if pick_card(ui, theme, ("who", &home.world), is_sel, "characters.character_hint", |ui| {
                card_title(ui, theme, &name);
                hint(ui, theme, &lives);
            }) {
                pick = Some(home.world.clone());
            }
        }
        if pick_card(ui, theme, ("who", "+new"), who.is_empty(), "characters.new_character_hint", |ui| {
            card_title(ui, theme, t("characters.new_character"));
        }) {
            somebody_new = true;
        }
    });
    widgets::hint::name_scroll_area(ui, list.id, t("characters.who"), "characters.characters_hint");

    ui.add_space(theme.spacing_sm);
    ui.separator();
    // Renaming is identity housekeeping, so it lives here; colours and
    // height are a session of their own, behind Edit look.
    ui.label(
        RichText::new(t("characters.name"))
            .size(theme.font_size_small)
            .color(theme.text_secondary()),
    );
    // A name may hold emoji: the pack's pictures (docs/design/emoji.md rung 5).
    widgets::emoji::text_box::show(egui::TextEdit::singleline(&mut state.player.character_name).desired_width(f32::INFINITY).layouter(&mut widgets::emoji::text_box::one_line), ui)
        .response
        .response
        .hint("characters.name_hint");
    ui.add_space(theme.spacing_xs);
    if widgets::Button::secondary(t("characters.edit_look"))
        .hint("characters.edit_look_hint")
        .show(ui, theme)
    {
        edit_look = true;
    }

    if let Some(world) = pick {
        state.player.launcher_who = world.clone();
        // Pairing validity, first increment: a character stays bound to its own
        // home until the file split, so picking WHO carries the home half of
        // WHERE with it. A selected server is left alone (any character may
        // visit an Open Net server).
        state.player.launcher_selected_world = world.clone();
        // Preview this character on the 3D stage (lib.rs applies the save).
        state.player.launcher_pending_load = Some(world);
    }
    if somebody_new {
        new_character(state);
    }
    if edit_look {
        state.build.showroom_mode = 1;
        state.build.showroom_return_to_picker = true;
    }
}

/// Compose the current selection into the pairing the Enter bar states. The
/// blocked reasons are the first-increment pairing rules from
/// docs/design/play-characters.md, section 3.
fn pairing(state: &GuiState) -> Pairing {
    let who = display_name(&state.player.character_name);
    match state.player.launcher_where_kind {
        LauncherWhere::Home => {
            let world = if state.player.launcher_selected_world.is_empty() {
                new_home_name()
            } else {
                state.player.launcher_selected_world.clone()
            };
            Pairing { who, world, shared: false, blocked: None }
        }
        LauncherWhere::Server => {
            let Some(row) = state.player.launcher_selected_server.as_deref().and_then(|id| servers::row(state, id)) else {
                return Pairing { who, world: t("characters.a_server").to_string(), shared: true, blocked: Some(t("characters.gone").to_string()) };
            };
            let blocked = (!row.live).then(|| t("where_you_live.connect_first").to_string());
            Pairing { who, world: row.name, shared: true, blocked }
        }
    }
}

/// The new-home row's Enter (increment 6, 3.9): when the row is the new home and your own home
/// has no save yet, the start and household chosen on it are remembered for your own home's save
/// (`persistence::live_save::choose_new_home`), which `save_slot::follow` makes once lib.rs records the pairing.
/// Returns the choice remembered.
fn remember_new_home(state: &GuiState) -> Option<wyl::Choice> {
    let new_home = state.player.launcher_where_kind == LauncherWhere::Home && state.player.launcher_selected_world.is_empty();
    if !new_home || places::own_home().is_some() {
        return None;
    }
    let choice = wyl::draft_choice(wyl::starts());
    humanity_systems::persistence::live_save::choose_new_home(&choice.start, &choice.household);
    log::info!("Characters: a new home, a {} ({})", choice.start, choice.household);
    Some(choice)
}

/// The Enter bar's name for the new-home row: your own home's save when it has one (a new
/// character moves into it), else "a new Cabin", the start chosen on the row.
fn new_home_name() -> String {
    match places::own_home() {
        Some(name) if !name.trim().is_empty() => name,
        Some(_) => t("characters.your_own_home").to_string(),
        None => {
            let starts = wyl::starts();
            let choice = wyl::draft_choice(starts);
            let name = starts.get(&choice.start).map(|s| s.name.clone()).unwrap_or(choice.start);
            tf("characters.a_new", &[("name", &name)])
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────
// Modes 1/2: the focused editors (wetroom mirror, bedroom wardrobe)
// ─────────────────────────────────────────────────────────────────────────

fn draw_editor(ctx: &Context, theme: &Theme, state: &mut GuiState) {
    let wardrobe = state.build.showroom_mode == 2;
    // "Edit look" from the picker borrows this same editor, so Done has to go
    // back where it came from instead of dropping you into the world.
    let from_picker = state.build.showroom_return_to_picker;
    // ONE column (2026-12-29; the operator, with the app in half a screen: "make the character editor fit properly on a
    // half-screen"): the one on the left held the character's name alone, and took a fifth of the window from the stage.
    let screen = ctx.content_rect();
    let width = (screen.width() * EDITOR_SHARE).clamp(EDITOR_MIN, EDITOR_MAX).min(screen.width() * COLUMN_AT_MOST);
    let right = ctx.root_ui(|root| egui::Panel::right("showroom_details")
        .resizable(false)
        .exact_size(width)
        .show(root, |ui| {
            ui.add_space(theme.spacing_md);
            ui.label(RichText::new(t("characters.edit_look")).size(theme.font_size_heading).strong().color(theme.text_primary()));
            hint(ui, theme, t("characters.orbit_line"));
            ui.add_space(theme.spacing_sm);
            // Done stands beside the tabs, in reach however far down the sliders somebody is (at the title it lay under the
            // page's own "?").
            let mut done = false;
            // The body and its clothes, one press apart (2026-12-29): the clothes were only at the
            // wardrobe in a home, and the operator, in "Edit look", found no way to try any on.
            ui.horizontal(|ui| {
                if widgets::Button::tab(t("characters.appearance"), !wardrobe).hint("characters.appearance_tab_hint").show(ui, theme) {
                    state.build.showroom_mode = 1;
                }
                if widgets::Button::tab(t("characters.wardrobe"), wardrobe).hint("characters.wardrobe_tab_hint").show(ui, theme) {
                    state.build.showroom_mode = 2;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    done = widgets::Button::primary(t("characters.done")).hint("characters.done_hint").show(ui, theme);
                });
            });
            if done {
                // The look goes to the shared world now (the look, 2026-11-09): once, when
                // Done is pressed, never while a slider is dragged.
                state.player.characters.look_send = true;
                if from_picker {
                    state.build.showroom_return_to_picker = false;
                    state.build.showroom_mode = 0;
                } else {
                    state.build.showroom_confirm = true;
                }
            }
            ui.add_space(theme.spacing_sm);

            // Scrolls (2026-11-09): with the body shape sliders the editor is taller than a small window.
            ScrollArea::vertical().id_salt("showroom_editor_scroll").auto_shrink([false, false]).show(ui, |ui| {
                if wardrobe {
                    draw_wardrobe(ui, theme, state);
                } else {
                    // The GAME character's name (separate from your chat profile).
                    // The picker has its own inline Name field; this one serves the
                    // in-world mirror, where there is no WHO column.
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t("characters.name")).color(theme.text_secondary()));
                        ui.text_edit_singleline(&mut state.player.character_name).hint("characters.name_in_mirror_hint");
                    });
                    ui.add_space(theme.spacing_sm);
                    draw_appearance(ui, theme, state);
                }

                ui.add_space(theme.spacing_sm);
                // Backdrop lives here, not in the picker: it is stage dressing for
                // editing, not part of the launch flow.
                draw_backdrop(ui, theme, state);
                ui.add_space(theme.spacing_md);
            });
        }))
        .response
        .rect;
    DRAWN.with(|d| d.set(Drawn { screen, who: egui::Rect::NOTHING, editor: right }));
}

// ─────────────────────────────────────────────────────────────────────────
// Shared pieces
// ─────────────────────────────────────────────────────────────────────────

/// One card to pick (a character, a home, a server): the card's frame the width there is, edged in
/// the accent when `selected` (`widgets::shelf::tile_frame`), what `add` draws inside it, and the
/// whole card one click target with a stable id, so a click anywhere on it picks it. Returns
/// whether it was clicked.
fn pick_card(ui: &mut egui::Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, selected: bool, hint_key: &'static str, add: impl FnOnce(&mut egui::Ui)) -> bool {
    let width = ui.available_width();
    let rect = ui.scope(|ui| widgets::shelf::tile_frame(ui, theme, width, selected, |ui, _| add(ui))).response.rect;
    // Interacted AFTER the card's words are drawn, so the card is on top of them and takes the
    // click wherever it lands (the words are not selectable).
    let resp = ui.interact(rect, ui.scope_id().with(("pick_card", id_salt)), egui::Sense::click()).hint(hint_key);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// A card's name, strong.
fn card_title(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(theme.font_size_body).strong().color(theme.text_primary())).selectable(false));
}

/// A muted contextual hint (the operator loves in-page help).
fn hint(ui: &mut egui::Ui, theme: &Theme, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(theme.font_size_small).color(theme.text_muted())).selectable(false));
}

/// A character's display name, with the same fallback the confirm handler uses
/// so the Enter sentence never disagrees with who you end up as.
fn display_name(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        t("characters.default_name").to_string()
    } else {
        trimmed.to_string()
    }
}

fn draw_appearance(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    faces::draw(ui, theme, state);
    rows::section(ui, theme, t("characters.body"));
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("characters.skin")).color(theme.text_secondary()));
        if ui.color_edit_button_rgb(&mut state.player.appearance.skin_tone).hint("characters.skin_hint").changed() {
            state.player.appearance_dirty = true;
        }
        ui.add_space(theme.spacing_md);
        ui.label(RichText::new(t("characters.hair")).color(theme.text_secondary()));
        if ui.color_edit_button_rgb(&mut state.player.appearance.hair_color).hint("characters.hair_hint").changed() {
            state.player.appearance_dirty = true;
        }
        ui.add_space(theme.spacing_md);
        ui.label(RichText::new(t("characters.eyes")).color(theme.text_secondary()));
        if ui.color_edit_button_rgb(&mut state.player.appearance.eye_color).hint("characters.eyes_hint").changed() {
            state.player.appearance_dirty = true;
        }
    });
    // The body (2026-11-09): one of the bodies data/characters/characters.ron lists (a female and a
    // male MakeHuman body), published by engine::animation; everyone you meet sees the one chosen.
    if !state.player.characters.body_choices.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("characters.body")).color(theme.text_secondary())).hint("characters.body_hint");
            for id in state.player.characters.body_choices.clone() {
                let selected = state.player.appearance.body_type == id;
                let label = humanity_core::i18n::t_dyn(&format!("characters.body_{id}"));
                if ui.selectable_label(selected, label).hint_dyn(&format!("characters.body_{id}_hint")).clicked() && !selected {
                    state.player.appearance.body_type = id;
                    state.player.appearance_dirty = true;
                }
            }
        });
    }
    // The height in metres (character animation rung 2a, 2026-11-09): the chosen body's own height
    // with the look's height, build and ancestry, measured from the body (engine::animation
    // publishes it), in place of the bare multiplier the slider carries underneath.
    let metres = state.player.characters.my_height_m;
    const SCALES: std::ops::RangeInclusive<f32> = 0.8..=1.2;
    let height_changed = rows::row(ui, theme, t("characters.height"), "characters.height_hint", ("", ""), |ui, piece| match piece {
        rows::Piece::Number => match metres.and_then(|m| typed::height(ui, m, state.player.appearance.height_scale, SCALES)) {
            Some(scale) => {
                state.player.appearance.height_scale = scale;
                true
            }
            None => false,
        },
        rows::Piece::Track => widgets::slider(ui, theme, egui::Slider::new(&mut state.player.appearance.height_scale, SCALES).show_value(false)).hint("characters.height_hint").changed(),
    });
    if height_changed {
        state.player.appearance_dirty = true;
    }
    draw_body_shape(ui, theme, state);
    draw_wearables(ui, theme, state);
    draw_details(ui, theme, state);
}

/// THE BODY'S SHAPE (2026-11-09; docs/design/character-animation.md section 14, the sliders): the chosen body's
/// sliders, as its data file lists them (`shape.sliders`, published by engine::animation into
/// `body_sliders`), each run under its group's heading. A slider from one end to the other (build,
/// proportions) shows its two ends in words and the body as made in the middle; a blend's sliders
/// (ancestry) are shares of one whole, so moving one moves the others and each shows its share. The
/// values go into `appearance.shape` by slider id (and to everyone you meet in your look); Reset
/// empties it and puts the height back to the body's own.
fn draw_body_shape(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::{t_dyn, t_marked};
    let blocks = match state.player.characters.body_sliders.get(&state.player.appearance.body_type).or_else(|| state.player.characters.body_sliders.values().next()) {
        Some(b) if !b.is_empty() => b.clone(),
        _ => return,
    };
    ui.add_space(theme.spacing_sm);
    rows::section(ui, theme, t("characters.shape"));
    widgets::glossary_words(ui, theme, t_marked("characters.shape_note"), theme.font_size_small, theme.text_muted());
    let mut group: Option<&str> = None;
    for block in &blocks {
        if group != Some(block.group.as_str()) {
            group = Some(block.group.as_str());
            ui.add_space(theme.spacing_xs);
            rows::part(ui, theme, t_dyn(&format!("characters.shape_group_{}", block.group)));
            let note = format!("characters.shape_group_{}_note", block.group);
            if humanity_core::i18n::has(&note) {
                hint(ui, theme, t_dyn(&note));
            }
        }
        if block.shares {
            draw_shape_shares(ui, theme, state, &block.sliders);
        } else {
            for id in &block.sliders {
                draw_shape_range(ui, theme, state, id);
            }
        }
    }
    ui.add_space(theme.spacing_xs);
    if ui.button(t("characters.shape_reset")).hint("characters.shape_reset_hint").clicked() {
        state.player.appearance.shape.clear();
        state.player.appearance.height_scale = 1.0;
        state.player.appearance_dirty = true;
    }
}

/// The id a look uses for "wears none" (a data id, not words).
const WEAR_NONE: &str = humanity_core::cosmetics::NOTHING;

/// THE HAIR, BROWS, LASHES AND THE SKIN'S AGE (2026-11-09, the look; docs/design/character-animation.md section 16):
/// MakeHuman's own, fitted to the body whatever its shape, chosen by id (data/characters/garments.ron)
/// and coloured by the hair colour above. "Default" leaves the choice to the wearer's defaults,
/// "None" wears none. Everyone you meet sees what you choose.
fn draw_wearables(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::t_dyn;
    let lists = state.player.characters.wearables.clone();
    if lists.is_empty() {
        return;
    }
    for (kind, ids) in &lists {
        let current = match kind.as_str() {
            "hair" => state.player.appearance.hair_style.clone(),
            "brows" => state.player.appearance.brows.clone(),
            "lashes" => state.player.appearance.lashes.clone(),
            "skin" => state.player.appearance.skin_age.clone(),
            _ => continue,
        };
        // A skin is chosen by its age, and "none" of it is one plain colour, not nothing worn.
        let skin = kind == "skin";
        let (none, none_hint, each_hint) = if skin {
            ("characters.skin_plain", "characters.skin_plain_hint", "characters.skin_age_hint")
        } else {
            ("characters.none", "characters.none_hint", "characters.wear_hint")
        };
        let mut chosen: Option<String> = None;
        rows::part(ui, theme, t_dyn(&format!("characters.wear_{kind}"))).hint_dyn(&format!("characters.wear_{kind}_hint"));
        ui.horizontal_wrapped(|ui| {
            let known = ids.iter().any(|id| *id == current) || current == WEAR_NONE;
            if ui.selectable_label(!known, t("characters.wear_default")).hint("characters.wear_default_hint").clicked() {
                chosen = Some(String::new());
            }
            if ui.selectable_label(current == WEAR_NONE, t_dyn(none)).hint_dyn(none_hint).clicked() {
                chosen = Some(WEAR_NONE.into());
            }
            for id in ids {
                let word = if skin { format!("characters.skin_age_{id}") } else { format!("characters.garment_{id}") };
                if ui.selectable_label(current == *id, t_dyn(&word)).hint_dyn(each_hint).clicked() {
                    chosen = Some(id.clone());
                }
            }
        });
        if let Some(c) = chosen.filter(|c| *c != current) {
            match kind.as_str() {
                "hair" => state.player.appearance.hair_style = c,
                "brows" => state.player.appearance.brows = c,
                "skin" => state.player.appearance.skin_age = c,
                _ => state.player.appearance.lashes = c,
            }
            state.player.appearance_dirty = true;
        }
    }
}

/// THE FACE AND BODY, FEATURE BY FEATURE (2026-11-09, the look; docs/design/character-animation.md
/// section 16): the chosen body's detail sliders (data/characters/details.ron, MakeHuman's detail
/// targets) and the muscles of people's recipe (data/characters/recipes/person.ron,
/// docs/design/bodies-from-bones.md), one group at a time, each folded until opened (open when a slider in it is moved off the
/// middle, with how many in its heading). A slider with two ends runs from one to
/// the other with the body as made in the middle; one with a single end from none to full. The
/// values go into `appearance.detail` by slider id (and to everyone you meet in your look, when Done
/// is pressed); each group has its own reset, and one resets them all.
fn draw_details(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    use humanity_core::i18n::{t_dyn, t_marked};
    let blocks = match state.player.characters.detail_sliders.get(&state.player.appearance.body_type).or_else(|| state.player.characters.detail_sliders.values().next()) {
        Some(b) if !b.is_empty() => b.clone(),
        _ => return,
    };
    ui.add_space(theme.spacing_sm);
    rows::section(ui, theme, t("characters.detail"));
    widgets::glossary_words(ui, theme, t_marked("characters.detail_note"), theme.font_size_small, theme.text_muted());
    // The hair's sliders are for the styles grown from the recipe.
    let grown = state.player.characters.grown_hair.contains(&state.player.appearance.hair_style);
    for block in blocks.iter().filter(|b| grown || b.group != humanity_core::player_look::HAIR) {
        let hint_key = format!("characters.detail_group_{}_hint", block.group);
        let detail = &state.player.appearance.detail;
        let of = |id: &String| detail.get(id).copied().unwrap_or(0.0);
        let set = block.sliders.iter().filter(|s| s.value_ids().iter().any(|id| of(id) != 0.0)).count();
        let muscles = block.group == humanity_core::player_look::MUSCLES;
        // Two different sides are shown as two sliders, whatever the switch says.
        let differ = block.sliders.iter().any(|s| s.paired && s.value_ids().windows(2).any(|w| of(&w[0]) != of(&w[1])));
        let mut title = t_dyn(&format!("characters.detail_group_{}", block.group)).to_string();
        if set > 0 {
            title = tf("characters.detail_group_set", &[("group", &title), ("n", &set)]);
        }
        // Each group's name on a bar of its own, the whole bar to press.
        ui.visuals_mut().collapsing_header_frame = true;
        let title = RichText::new(title).strong().color(if set > 0 { theme.accent() } else { theme.text_primary() });
        let r = egui::CollapsingHeader::new(title).id_salt(("detail_group", &block.group)).default_open(set > 0).show(ui, |ui| {
            let mut same = !state.player.characters.sides_apart && !differ;
            if muscles && widgets::with_hint(ui, "characters.muscle_same_sides_hint", |ui| widgets::toggle(ui, theme, t("characters.muscle_same_sides"), &mut same)) {
                state.player.characters.sides_apart = !same;
                if same {
                    // Both sides take the left's value.
                    for ids in block.sliders.iter().filter(|s| s.paired).map(|s| s.value_ids()) {
                        let v = state.player.appearance.detail.get(&ids[0]).copied().unwrap_or(0.0);
                        set_detail(state, &ids, v);
                    }
                }
            }
            for s in &block.sliders {
                if !muscles {
                    draw_detail_slider(ui, theme, state, s, &[s.id.clone()], t_dyn(&format!("characters.detail_{}", s.id)), &hint_key);
                    continue;
                }
                let (name, hint) = (t_dyn(&format!("characters.muscle_{}", s.id)), format!("characters.muscle_{}_hint", s.id));
                let ids = s.value_ids();
                if same || !s.paired {
                    draw_detail_slider(ui, theme, state, s, &ids, name, &hint);
                } else {
                    for (id, side) in ids.iter().zip(["characters.muscle_left", "characters.muscle_right"]) {
                        draw_detail_slider(ui, theme, state, s, std::slice::from_ref(id), &tf(side, &[("muscle", &name)]), &hint);
                    }
                }
            }
            if ui.button(t("characters.detail_reset_group")).hint("characters.detail_reset_group_hint").clicked() {
                for s in &block.sliders {
                    set_detail(state, &s.value_ids(), 0.0);
                }
            }
        });
        r.header_response.hint_dyn(&hint_key);
    }
    ui.add_space(theme.spacing_xs);
    if !state.player.appearance.detail.is_empty() && ui.button(t("characters.detail_reset_all")).hint("characters.detail_reset_all_hint").clicked() {
        state.player.appearance.detail.clear();
        state.player.appearance_dirty = true;
    }
}

/// Put one value into these detail ids of the look, to a hundredth as the look carries it; 0 is the body
/// as made and leaves the look.
fn set_detail(state: &mut GuiState, ids: &[String], v: f32) {
    let q = (v * 100.0).round() / 100.0;
    for id in ids {
        if q == 0.0 {
            state.player.appearance.detail.remove(id);
        } else {
            state.player.appearance.detail.insert(id.clone(), q);
        }
    }
    state.player.appearance_dirty = true;
}

/// One detail slider: its name, its low end's words, the track, its high end's words. It shows the first
/// of `ids` and moves them all. A group's hint explains its sliders (the brief's "a hint per group"); a
/// muscle has its own.
fn draw_detail_slider(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, s: &humanity_core::player_look::DetailSliderView, ids: &[String], name: &str, hint_key: &str) {
    use humanity_core::i18n::t_dyn;
    let range = if s.single { 0.0..=1.0 } else { -1.0..=1.0 };
    let mut v = state.player.appearance.detail.get(&ids[0]).copied().unwrap_or(0.0);
    let end = |id: &str| t_dyn(&format!("characters.detail_end_{id}"));
    let changed = rows::slider(ui, theme, name, hint_key, (end(&s.low), end(&s.high)), &mut v, range, (0.0, 0.01, ""));
    if changed {
        set_detail(state, ids, v);
    }
}

/// One slider from its low end to its high end, the body as made in the middle: its name, then the
/// two ends in words either side of the track.
fn draw_shape_range(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, id: &str) {
    use humanity_core::i18n::t_dyn;
    let key = format!("characters.shape_{id}");
    let mut v = state.player.appearance.shape.get(id).copied().unwrap_or(humanity_core::player_look::SHAPE_MIDDLE);
    let ends = (t_dyn(&format!("{key}_low")), t_dyn(&format!("{key}_high")));
    let changed = rows::slider(ui, theme, t_dyn(&key), &format!("{key}_hint"), ends, &mut v, 0.0..=1.0, (humanity_core::player_look::SHAPE_MIDDLE, 0.005, ""));
    if changed {
        state.player.appearance.shape.insert(id.to_string(), v.clamp(0.0, 1.0));
        state.player.appearance_dirty = true;
    }
}

/// A blend's sliders: each part's share of one whole (a look without them is an even mix). Moving
/// one moves the others in proportion, so they always add up to 100%, as MakeHuman's own do.
fn draw_shape_shares(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, parts: &[String]) {
    use humanity_core::i18n::t_dyn;
    let raw: Vec<Option<f32>> = parts.iter().map(|p| state.player.appearance.shape.get(p).copied()).collect();
    let mut shares = humanity_core::player_look::blend_shares(&raw);
    let mut moved: Option<(usize, f32)> = None;
    for (k, id) in parts.iter().enumerate() {
        let key = format!("characters.shape_{id}");
        let mut v = shares[k];
        if rows::slider(ui, theme, t_dyn(&key), &format!("{key}_hint"), ("", ""), &mut v, 0.0..=1.0, (0.0, 0.01, "%")) {
            moved = Some((k, v.clamp(0.0, 1.0)));
        }
    }
    if let Some((k, v)) = moved {
        rebalance_shares(&mut shares, k, v);
        for (id, s) in parts.iter().zip(&shares) {
            state.player.appearance.shape.insert(id.clone(), *s);
        }
        state.player.appearance_dirty = true;
    }
}

/// Set share `k` to `v` and scale the others so all still add up to one (in proportion to what they
/// were; evenly when the others were all nothing).
pub(crate) fn rebalance_shares(shares: &mut [f32], k: usize, v: f32) {
    let n = shares.len();
    if k >= n {
        return;
    }
    let v = v.clamp(0.0, 1.0);
    let others: f32 = shares.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, s)| *s).sum();
    for (i, s) in shares.iter_mut().enumerate() {
        if i == k {
            *s = v;
        } else if others > 1e-6 {
            *s *= (1.0 - v) / others;
        } else if n > 1 {
            *s = (1.0 - v) / (n - 1) as f32;
        }
    }
}

fn draw_wardrobe(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let slot_ids: Vec<String> = state.prefs.equipment_slots.iter().map(|(id, _)| id.clone()).collect();
    // Then the space suit's colour, and its mounts for armor (data/characters/layers.ron), in the catalog's order.
    let mut slots: Vec<(&str, bool)> = slot_ids.iter().map(|s| (s.as_str(), false)).collect();
    let list = state.player.cosmetics_list.clone();
    for (_, _, s) in &list {
        if !slots.iter().any(|(id, _)| id == s) {
            slots.push((s.as_str(), true));
        }
    }
    // Whole sets first (data/cosmetics/sets.csv).
    static SETS: std::sync::LazyLock<Vec<humanity_core::cosmetics::LookSet>> = std::sync::LazyLock::new(|| humanity_core::cosmetics::load_sets(&humanity_core::storage::data_dir()));
    if !SETS.is_empty() {
        rows::section(ui, theme, t("characters.sets"));
        ui.horizontal_wrapped(|ui| {
            for set in SETS.iter() {
                let name = humanity_core::i18n::t_dyn(&format!("characters.set_{}", set.id)).to_string();
                if ui.selectable_label(set.is_on(&state.player.outfit), name).hint("characters.set_hint").clicked() {
                    set.put_on(&mut state.player.outfit);
                    state.player.outfit_dirty = true;
                }
            }
        });
    }
    let mut armor = false;
    for (slot, mount) in slots {
        let current = state.player.outfit.equipped.get(slot).cloned();
        // Cosmetics available for this slot (id, name).
        let items: Vec<(String, String)> = list
            .iter()
            .filter(|(_, _, s)| s == slot)
            .map(|(id, name, _)| (id.clone(), name.clone()))
            .collect();
        // Nothing to offer here: only what is still worn there keeps its row, so it can come off.
        if items.is_empty() && current.is_none() {
            continue;
        }
        if mount && !armor && slot != humanity_core::cosmetics::UNDERSUIT {
            armor = true;
            rows::section(ui, theme, t("characters.armor"));
            ui.label(RichText::new(t("characters.armor_note")).size(theme.font_size_small).color(theme.text_muted()));
        }
        let name = if mount { humanity_core::i18n::t_dyn(&format!("characters.mount_{slot}")).to_string() } else { cap(slot) };
        rows::part(ui, theme, &name);
        // A thing is worn there, not a look: it stays on until it is taken off in the world.
        if let Some(id) = current.as_deref().filter(|id| !humanity_core::cosmetics::is_look(id)) {
            let name = state.prefs.item_registry.items.get(id).map_or(id, |d| d.name.as_str());
            ui.label(RichText::new(tf("characters.wears_a_thing", &[("item", &name)])).color(theme.text_muted()));
            continue;
        }
        ui.horizontal_wrapped(|ui| {
            // A place the game dresses by itself (the top and the shoes) has Default, no choice made, beside None, nothing worn.
            // The space suit is one too: everybody has it on who did not take it off.
            let dressed = state.player.characters.dressed_slots.contains(slot) || slot == humanity_core::cosmetics::UNDERSUIT;
            if dressed && ui.selectable_label(current.is_none(), t("characters.wear_default")).hint("characters.wear_default_hint").clicked() {
                state.player.outfit.take_off(slot);
                state.player.outfit_dirty = true;
            }
            let none = current.as_deref() == Some(WEAR_NONE) || (!dressed && current.is_none());
            if ui.selectable_label(none, t("characters.none")).hint("characters.take_off_hint").clicked() {
                state.player.outfit.put_on(slot, WEAR_NONE.to_string(), 0, 0);
                state.player.outfit_dirty = true;
            }
            for (id, name) in &items {
                let selected = current.as_deref() == Some(id.as_str());
                if ui.selectable_label(selected, name).hint("characters.wear_hint").clicked() {
                    state.player.outfit.put_on(slot, id.clone(), 0, 0);
                    state.player.outfit_dirty = true;
                }
            }
        });
    }
}

fn draw_backdrop(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    rows::section(ui, theme, t("characters.backdrop"));
    let n = state.build.showroom_backdrop_names.len().max(1);
    ui.horizontal(|ui| {
        if ui.button(RichText::new("  <  ")).hint("characters.backdrop_prev_hint").clicked() {
            state.build.showroom_backdrop = (state.build.showroom_backdrop + n - 1) % n;
        }
        let name = state
            .build.showroom_backdrop_names
            .get(state.build.showroom_backdrop)
            .cloned()
            .unwrap_or_default();
        ui.label(RichText::new(name).color(theme.text_secondary()));
        if ui.button(RichText::new("  >  ")).hint("characters.backdrop_next_hint").clicked() {
            state.build.showroom_backdrop = (state.build.showroom_backdrop + 1) % n;
        }
    });
}

/// Capitalize a slot id for display ("chest" -> "Chest").
fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
#[path = "showroom_tests.rs"]
pub(crate) mod tests;
