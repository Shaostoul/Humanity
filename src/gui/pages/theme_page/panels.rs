//! The Theme page's Panels and backgrounds: a pattern or a picture behind every page, a tint over it, and
//! how solid the boxes on it are (gui/theme/ground.rs draws it). The page itself is the sample.
//!
//! The panels' own colours are in Colors: this is what lies on them.

use std::path::Path;

use egui::{CornerRadius, Sense, Stroke, StrokeKind, Vec2};
use humanity_core::i18n::{t, t_dyn};

use super::rows::Look;
use crate::gui::theme::ground::{self, Read, KINDS, MOST_BYTES};
use crate::gui::theme::ground_look::GroundLook;
use crate::gui::theme::ready::ReadyMade;
use crate::gui::theme::{Theme, LINE};
use crate::gui::widgets::file_browser::{file_picker_modal, FilePickerResult, FilePickerState};
use crate::gui::widgets::{self, touch, with_hint, Button, Hint};
use crate::gui::GuiState;

/// A tile's picture and the line for its name.
const TILE: Vec2 = Vec2::new(152.0, 92.0);
const NAME: f32 = 22.0;

/// What the part remembers while the app runs.
#[derive(Default)]
pub struct Panels {
    picker: Option<FilePickerState>,
    /// Why the last picture was not added: a key of the words.
    pub said: Option<&'static str>,
}

/// Draw the part. True when a value was changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState) -> bool {
    let look = Look::of(theme);
    let drawn = theme.clone();
    let mut ground = theme.ground.clone();
    let panels = &mut state.prefs.theme_page.panels;
    look.card(ui, t("theme_page.panels.title"), t("theme_page.panels.note"), |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(8.0);
            if tile(ui, &drawn, t("theme_page.panels.nothing"), "") {
                ground.file.clear();
            }
            for (file, name) in ground::all().iter() {
                if tile(ui, &drawn, name, file) {
                    // How strong suits a pattern hides a picture, and the other way about.
                    if GroundLook::is_pattern(file) != GroundLook::is_pattern(&ground.file) || ground.file.is_empty() {
                        ground.strength = if GroundLook::is_pattern(file) { GroundLook::default().strength } else { 0.5 };
                    }
                    ground.file.clone_from(file);
                }
            }
        });
        ui.add_space(drawn.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            if Button::secondary(t("theme_page.panels.add")).hint("theme_page.panels.add_hint").show(ui, &drawn) {
                panels.said = None;
                panels.picker = Some(FilePickerState::new(&KINDS, MOST_BYTES).with_pick_verb(t("theme_page.panels.add_verb")));
            }
            if Button::secondary(t("theme_page.icons.open_folder")).hint("theme_page.panels.open_folder_hint").show(ui, &drawn) {
                crate::gui::pages::settings::open_in_file_manager(&ground::path(""));
            }
        });
        if let Some(said) = panels.said {
            look.warn(ui, &drawn, t_dyn(said));
        }
        if !ground.file.is_empty() && matches!(ground::read(ui.ctx(), &ground.file, ground.size), Read::Missing) {
            look.warn(ui, &drawn, &humanity_core::i18n::tf("theme_page.panels.missing", &[("file", &ground.file)]));
        }
        if ground::hard_to_read(ui.ctx(), &drawn) {
            look.warn(ui, &drawn, t("theme_page.panels.hard_to_read"));
        }
    });
    look.card(ui, t("theme_page.panels.how"), "", |ui| {
        let (some, pattern) = (!ground.file.is_empty(), GroundLook::is_pattern(&ground.file));
        // What does nothing to the one chosen is not offered.
        if some {
            with_hint(ui, "theme_page.panels.strength_hint", |ui| look.percent(ui, t("theme_page.panels.strength"), &mut ground.strength, GroundLook::STRENGTH));
        }
        if pattern {
            with_hint(ui, "theme_page.panels.size_hint", |ui| look.percent(ui, t("theme_page.panels.size"), &mut ground.size, GroundLook::SIZE));
            with_hint(ui, "theme_page.panels.color_hint", |ui| look.named_color(ui, t("theme_page.panels.color"), &mut ground.color));
        }
        with_hint(ui, "theme_page.panels.tint_hint", |ui| look.named_color(ui, t("theme_page.panels.tint"), &mut ground.tint));
        with_hint(ui, "theme_page.panels.boxes_hint", |ui| look.percent(ui, t("theme_page.panels.boxes"), &mut ground.boxes, GroundLook::BOXES));
        look.note(ui, t("theme_page.panels.own_colors"));
    });
    let changed = ground != theme.ground;
    theme.ground = ground;
    changed
}

/// The chooser of a picture's file, over the page while it is open. True when one was put behind the pages.
pub(super) fn picker(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) -> bool {
    let panels = &mut state.prefs.theme_page.panels;
    let Some(mut picker) = panels.picker.take() else { return false };
    match file_picker_modal(ctx, theme, &mut picker, t("theme_page.panels.add")) {
        FilePickerResult::Open => panels.picker = Some(picker),
        FilePickerResult::Cancelled => {}
        FilePickerResult::Picked(paths) => return paths.first().is_some_and(|path| put(path, theme, panels)),
    }
    false
}

/// Add the picture at `path` to the folder, and put it behind the pages.
pub(super) fn put(path: &Path, theme: &mut Theme, panels: &mut Panels) -> bool {
    match ground::add(path) {
        Ok(file) => {
            theme.ground.strength = if GroundLook::is_pattern(&file) { GroundLook::default().strength } else { 0.5 };
            theme.ground.file = file;
            panels.said = None;
            true
        }
        Err(why) => {
            panels.said = Some(why);
            false
        }
    }
}

/// One of the files on the panels' own colour, in the look's ink, with its name under it. True when pressed.
fn tile(ui: &mut egui::Ui, theme: &Theme, name: &str, file: &str) -> bool {
    let on = theme.ground.file == file;
    let (rect, response) = ui.allocate_exact_size((TILE + Vec2::new(0.0, NAME)).max(touch::min(ui)), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
    let response = response.hint(if file.is_empty() { "theme_page.panels.nothing_hint" } else { "theme_page.panels.tile_hint" });
    if ui.is_rect_visible(rect) {
        let picture = egui::Rect::from_min_size(rect.min, Vec2::new(rect.width(), rect.height() - NAME));
        let round = CornerRadius::same(theme.border_radius.min(12.0) as u8);
        // Strong enough to tell one from another, whatever the page has.
        let strength = if GroundLook::is_pattern(file) { theme.ground.strength.max(0.35) } else { 1.0 };
        ground::sample(ui.painter(), picture, round, theme.bg_panel(), &GroundLook { strength, ..theme.ground.sane() }, file);
        let edge = if on { Stroke::new(3.0_f32, theme.accent()) } else if response.hovered() { theme.hover_stroke() } else { Stroke::new(LINE, theme.border()) };
        ui.painter().rect_stroke(picture, round, edge, StrokeKind::Inside);
        let mut job = egui::text::LayoutJob::simple_singleline(name.to_string(), egui::FontId::proportional(theme.font_size_small), if on { theme.text_primary() } else { theme.text_secondary() });
        job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width());
        let words = ui.painter().layout_job(job);
        let at = egui::pos2(rect.left(), rect.bottom() - NAME / 2.0 - words.size().y / 2.0);
        ui.painter().galley(at, words, theme.text_primary());
    }
    widgets::focus_ring(ui, theme, &response);
    response.clicked()
}
