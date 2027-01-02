//! The Theme page's Themes: a whole look in one press. The ready-made ones, the person's own, kept under a
//! name, and someone else's, from a file or pasted (gui/theme/share.rs says what a theme may hold).
//!
//! Each is a tile drawn in its own colours, so a person sees it before they press it. One pressed shows
//! everywhere at once and is kept by Save theme like any other change; Undo puts back the last saved look.

use std::path::PathBuf;

use egui::{Align2, CornerRadius, FontId, Sense, Stroke, StrokeKind, Vec2};
use humanity_core::i18n::{t, tf};
use humanity_core::reuse;
use serde_json::{Map, Value};

use super::rows::Look;
use crate::gui::theme::share::{self, Own, ThemeFile, Worn, MOST_BYTES, MOST_LETTERS};
use crate::gui::theme::{ground, ready, Theme, LINE};
use crate::gui::widgets::file_browser::{file_picker_modal, FilePickerResult, FilePickerState};
use crate::gui::widgets::{self, file_caution, touch, Button, Hint, TouchField};
use crate::gui::{GuiState, ToastKind};

const TILE: Vec2 = Vec2::new(176.0, 104.0);

/// What the part remembers while the app runs.
#[derive(Default)]
pub struct Themes {
    /// The name the look is kept under, and who made it, as typed.
    pub name: String,
    pub by: String,
    /// A theme someone sent, as pasted.
    pub pasted: String,
    /// What happened to the last one opened or pasted, and whether it was put on.
    pub said: Option<(String, bool)>,
    own: Vec<Own>,
    // reuse: site: the person's own themes, tagged with the folder's version; with the switch off they are
    // read each time.
    own_at: Option<u64>,
    picker: Option<FilePickerState>,
    /// The folder of the person's own; None is the data folder's. A test has one of its own.
    pub folder: Option<PathBuf>,
}

impl Themes {
    fn folder(&self) -> PathBuf {
        self.folder.clone().unwrap_or_else(|| humanity_core::storage::data_dir().join(share::OWN_FOLDER))
    }

    fn read_own(&mut self) {
        let version = ready::version();
        if !reuse::keeps(self.own_at, version, reuse::enabled()) {
            self.own = share::own_in(&self.folder());
            self.own_at = Some(version);
        }
    }

    /// Put on a theme someone made, and say what it was and what of it could not be used.
    fn put_on(&mut self, theme: &mut Theme, read: Result<ThemeFile, share::Why>) -> bool {
        let mut file = match read {
            Ok(file) => file,
            Err(why) => {
                self.said = Some((humanity_core::i18n::t_dyn(why).to_string(), false));
                return false;
            }
        };
        // Their picture 1 is not this person's picture 1: what the app comes with stays, as strong as it is there.
        let theirs = file.values.get_mut("ground").and_then(Value::as_object_mut).filter(|g| g.get("file").and_then(Value::as_str).is_some_and(ground::is_mine));
        let picture = theirs.map(|ground| ground.retain(|name, _| name != "file" && name != "strength"));
        let mut left = theme.wear(&file.values);
        left.extend(picture.map(|()| "ground.file".to_string()));
        let name = if file.name.is_empty() { t("theme_page.themes.unnamed") } else { file.name.as_str() };
        let mut said = if file.by.is_empty() { tf("theme_page.themes.put_on", &[("name", &name)]) } else { tf("theme_page.themes.put_on_by", &[("name", &name), ("by", &file.by)]) };
        if !left.is_empty() {
            // Named, so it can be put right by whoever made it; a few of them say enough.
            let some = left.iter().take(8).map(|name| name.chars().take(MOST_LETTERS).collect::<String>()).collect::<Vec<_>>().join(", ");
            said.push(' ');
            said.push_str(&tf("theme_page.themes.left_out", &[("n", &left.len()), ("names", &some)]));
        }
        self.said = Some((said, true));
        (self.name, self.by) = (file.name, file.by);
        true
    }
}

/// Draw the part. True when the look was changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState) -> bool {
    let look = Look::of(theme);
    let now = share::values_of(theme);
    let mut wear: Option<Map<String, Value>> = None;
    state.prefs.theme_page.themes.read_own();

    look.card(ui, t("theme_page.themes.ready"), t("theme_page.themes.ready_note"), |ui| {
        tiles(ui, |ui| {
            for made in share::all().iter() {
                if tile(ui, theme, &made.name, &made.worn, share::is_on(&made.worn.values, theme)) {
                    wear = Some(made.worn.values.clone());
                }
            }
        });
    });
    look.card(ui, t("theme_page.themes.yours"), t("theme_page.themes.yours_note"), |ui| yours(ui, theme, state, &look, &now, &mut wear));
    let mut changed = false;
    look.card(ui, t("theme_page.themes.theirs"), t("theme_page.themes.theirs_note"), |ui| changed = theirs(ui, theme, state, &look));
    if let Some(values) = wear {
        theme.wear(&values);
        state.prefs.theme_page.themes.said = None;
        changed = true;
    }
    changed
}

/// The chooser of a theme's file, over the page while it is open. True when a theme was put on.
pub(super) fn picker(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) -> bool {
    let themes = &mut state.prefs.theme_page.themes;
    let Some(mut picker) = themes.picker.take() else { return false };
    match file_picker_modal(ctx, theme, &mut picker, t("theme_page.themes.open")) {
        FilePickerResult::Open => themes.picker = Some(picker),
        FilePickerResult::Cancelled => {}
        FilePickerResult::Picked(paths) => {
            if let Some(path) = paths.first() {
                return themes.put_on(theme, ThemeFile::open(path));
            }
        }
    }
    false
}

fn tiles(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(8.0);
        contents(ui);
    });
}

/// One theme in its own colours: its name on its page, and a box on it with its words, its button and its
/// colours for done, careful and danger. True when it was pressed.
fn tile(ui: &mut egui::Ui, theme: &Theme, name: &str, worn: &Worn, on: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(TILE.max(touch::min(ui)), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
    let response = response.hint("theme_page.themes.tile_hint");
    if ui.is_rect_visible(rect) {
        let own = &worn.look;
        let round = |r: f32| CornerRadius::same(r.min(12.0) as u8);
        let p = ui.painter();
        p.rect(rect, round(theme.border_radius), own.bg_panel(), Stroke::new(LINE, theme.border()), StrokeKind::Inside);
        let words = |words: &str, size: f32, color, width: f32| {
            let mut job = egui::text::LayoutJob::simple_singleline(words.to_string(), FontId::proportional(size), color);
            job.wrap = egui::text::TextWrapping::truncate_at_width(width);
            p.layout_job(job)
        };
        let title = words(name, theme.font_size_body, own.text_primary(), rect.width() - 20.0);
        p.galley(rect.min + Vec2::new(10.0, 8.0), title, own.text_primary());
        let card = egui::Rect::from_min_max(rect.min + Vec2::new(10.0, 36.0), rect.max - Vec2::splat(10.0));
        let line = Stroke::new(own.lines.width.clamp(0.0, 3.0), own.border());
        p.rect(card, round(own.border_radius), own.bg_card(), line, StrokeKind::Inside);
        let button = egui::Rect::from_min_size(card.min + Vec2::splat(9.0), Vec2::new(52.0, card.height() - 18.0));
        p.rect_filled(button, round(own.border_radius_widget), own.accent());
        // "Aa": letters to see the ink by, in every language.
        let sample = |color| words("Aa", theme.font_size_body, color, 40.0);
        let ink = own.text_on_accent();
        p.galley(Align2::CENTER_CENTER.anchor_size(button.center(), sample(ink).size()).min, sample(ink), ink);
        let quiet = sample(own.text_secondary());
        p.galley(Align2::LEFT_CENTER.anchor_size(egui::pos2(button.right() + 10.0, card.center().y), quiet.size()).min, quiet, own.text_secondary());
        for (at, color) in [own.success(), own.warning(), own.danger()].into_iter().enumerate() {
            p.circle_filled(egui::pos2(card.right() - 12.0 - 13.0 * at as f32, card.center().y), 4.5, color);
        }
        if on {
            p.rect_stroke(rect, round(theme.border_radius), Stroke::new(3.0_f32, theme.accent()), StrokeKind::Outside);
        } else if response.hovered() {
            p.rect_stroke(rect, round(theme.border_radius), theme.hover_stroke(), StrokeKind::Outside);
        }
    }
    widgets::focus_ring(ui, theme, &response);
    response.clicked()
}

/// The person's own: the look now, kept under a name, and those kept before.
fn yours(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, look: &Look, now: &Map<String, Value>, wear: &mut Option<Map<String, Value>>) {
    let time = ui.input(|i| i.time);
    let mut said: Option<(&str, ToastKind)> = None;
    let themes = &mut state.prefs.theme_page.themes;
    ui.horizontal_wrapped(|ui| {
        for (words, hint, typed) in [
            ("theme_page.themes.name", "theme_page.themes.name_hint", &mut themes.name),
            ("theme_page.themes.by", "theme_page.themes.by_hint", &mut themes.by),
        ] {
            let words = humanity_core::i18n::t_dyn(words);
            ui.add(egui::TextEdit::singleline(typed).touch(ui).char_limit(MOST_LETTERS).hint_text(words).desired_width(200.0)).called(words).hint(hint);
        }
        let file = ThemeFile::of(now.clone(), &themes.name, &themes.by);
        // Another by the same name goes when this one is kept: the button says so.
        let there = themes.own.iter().any(|own| own.path == file.path(&themes.folder()));
        let (words, hint) = if there { ("theme_page.themes.replace", "theme_page.themes.replace_hint") } else { ("theme_page.themes.keep", "theme_page.themes.keep_hint") };
        let keep = ui.add_enabled_ui(!file.name.is_empty(), |ui| Button::primary(humanity_core::i18n::t_dyn(words)).hint(hint).show(ui, theme)).inner;
        if keep {
            said = Some(if file.keep(&themes.folder()) { ("theme_page.themes.kept", ToastKind::Success) } else { ("theme_page.not_saved", ToastKind::Error) });
        }
    });
    ui.add_space(theme.spacing_sm);
    if themes.own.is_empty() {
        look.note(ui, t("theme_page.themes.none_yet"));
    }
    let mut removed = None;
    tiles(ui, |ui| {
        for Own { path, file, worn } in &themes.own {
            ui.vertical(|ui| {
                ui.set_width(TILE.x);
                if tile(ui, theme, &file.name, worn, share::is_on(&worn.values, theme)) {
                    *wear = Some(worn.values.clone());
                }
                ui.horizontal_wrapped(|ui| {
                    if Button::secondary(t("theme_page.themes.copy")).hint("theme_page.themes.copy_hint").show(ui, theme) {
                        ui.ctx().copy_text(file.text());
                        said = Some(("theme_page.themes.copied", ToastKind::Info));
                    }
                    if Button::secondary(t("theme_page.themes.file")).hint("theme_page.themes.file_hint").show(ui, theme) {
                        file_caution::show_in_folder(path);
                    }
                    if widgets::hold_to_confirm(ui, theme, ui.scope_id().with(("remove", path)), "\u{00D7}", 1.0, t("theme_page.themes.remove_hint")) { // hint-exempt: its tooltip argument is its hint
                        removed = Some(path.clone());
                    }
                });
            });
        }
    });
    if let Some(path) = removed {
        let gone = std::fs::remove_file(&path).inspect_err(|e| log::warn!("Theme: {} stays: {e}", path.display())).is_ok();
        ready::changed();
        said = Some(if gone { ("theme_page.themes.removed", ToastKind::Info) } else { ("theme_page.themes.not_removed", ToastKind::Error) });
    }
    if let Some((words, kind)) = said {
        state.toast(humanity_core::i18n::t_dyn(words), kind, time);
    }
}

/// Someone else's, from a file or pasted. True when it was put on.
fn theirs(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState, look: &Look) -> bool {
    let themes = &mut state.prefs.theme_page.themes;
    let mut read = None;
    if Button::secondary(t("theme_page.themes.open")).hint("theme_page.themes.open_hint").show(ui, theme) {
        themes.picker = Some(FilePickerState::new(&["json"], MOST_BYTES).with_pick_verb(t("theme_page.themes.open_verb")));
    }
    ui.add_space(theme.spacing_sm);
    let words = t("theme_page.themes.paste");
    let width = ui.available_width().min(560.0);
    ui.add(egui::TextEdit::multiline(&mut themes.pasted).touch(ui).hint_text(words).desired_rows(3).desired_width(width).font(egui::TextStyle::Monospace)).called(words).hint("theme_page.themes.paste_hint");
    let there = !themes.pasted.trim().is_empty();
    if ui.add_enabled_ui(there, |ui| Button::secondary(t("theme_page.themes.use_pasted")).hint("theme_page.themes.use_pasted_hint").show(ui, theme)).inner {
        read = Some(ThemeFile::read(&themes.pasted));
    }
    let changed = read.is_some_and(|read| themes.put_on(theme, read));
    if changed {
        themes.pasted.clear();
    }
    match &themes.said {
        Some((said, true)) => look.note(ui, said),
        Some((said, false)) => look.warn(ui, theme, said),
        None => {}
    }
    changed
}
