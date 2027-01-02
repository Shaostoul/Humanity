//! The Theme page's Text: how the words are drawn (gui/theme/text_look.rs), a sample to see it on, and how
//! large each kind of words is.

use egui::{FontFamily, Id, PopupCloseBehavior, RichText, ScrollArea};
use humanity_core::i18n::{t, tf};

use super::rows::{heading, size, Look};
use crate::gui::theme::text_look::TextLook;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, drop_down, with_hint, Button, Hint, TouchField};
use crate::gui::{fonts, GuiState};

/// The least a group's rows need: a name, its slider and the value.
const GROUP: f32 = 360.0;

/// How tall the list of fonts is, in points.
const LIST: f32 = 340.0;

/// Draw the part. True when a value was changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState) -> bool {
    let look = Look::of(theme);
    // The controls are drawn in a copy of the look, so each can hold one of its values open.
    let drawn = theme.clone();
    let mut text = theme.text.clone();
    let reduce = state.prefs.settings.reduce_motion;
    look.card(ui, t("theme_page.text.title"), t("theme_page.text.note"), |ui| {
        // The font stays the one chosen: a ready-made look is about how it is drawn.
        let mut rest = TextLook { font: String::new(), weight: TextLook::default().weight, ..text.clone() };
        look.ready_made(ui, &drawn, &mut rest);
        text = TextLook { font: text.font.clone(), weight: text.weight, ..rest };
        let from = text.clone();
        ui.add_space(drawn.spacing_sm);
        let columns = [3_usize, 2].into_iter().find(|&n| ui.available_width() >= n as f32 * GROUP).unwrap_or(1);
        widgets::columns_or_stacked(ui, columns, GROUP, |ui, column| {
            for at in (0..3).filter(|at| at % columns == column) {
                match at {
                    0 => font(ui, &drawn, &look, &mut text, reduce),
                    1 => border(ui, &drawn, &look, &mut text),
                    _ => shadow(ui, &drawn, &look, &mut text),
                }
                ui.add_space(drawn.spacing_md);
            }
        });
        begin(&from, &mut text);
    });
    let mut changed = text != theme.text;
    theme.text = text;
    look.card(ui, t("theme_page.text.sample"), "", |ui| sample(ui, &drawn));
    look.card(ui, t("theme_page.text.sizes"), "", |ui| changed |= sizes(ui, &look, theme, state));
    changed
}

/// A colour picked for what is not there yet puts it there, as the icons' rows do.
fn begin(from: &TextLook, text: &mut TextLook) {
    if text.border_color != from.border_color && !text.has_border() {
        text.border = 1.0;
    }
    if text.shadow_color != from.shadow_color && !text.has_shadow() {
        text.shadow_y = 2.0;
    }
}

fn font(ui: &mut egui::Ui, theme: &Theme, look: &Look, text: &mut TextLook, reduce: bool) {
    heading(ui, theme, t("theme_page.text.font_and_room"));
    let own = t("theme_page.text.font_own");
    let shown = if text.font.is_empty() { own.to_string() } else { text.font.clone() };
    look.named(ui, t("theme_page.text.font"), egui::Sense::hover(), |ui| {
        let words = RichText::new(&shown).size(theme.font_size_body).color(theme.text_primary());
        let button = ui.add(egui::Button::new(words).truncate()).called(t("theme_page.text.font")).hint("theme_page.text.font_hint");
        let list = Id::unique("theme_font_list");
        let picked = drop_down::drop_down(&button, list, false, PopupCloseBehavior::CloseOnClickOutside, |ui| choices(ui, theme, &text.font, reduce)).flatten();
        if let Some(name) = picked {
            text.font = name;
            egui::Popup::close_id(ui.ctx(), list);
        }
    });
    if !fonts::chosen_works(ui.ctx()) {
        look.warn(ui, theme, &tf("theme_page.text.font_not_here", &[("font", &text.font)]));
    }
    let weights = fonts::weights(&text.font);
    if let ([lightest, .., heaviest], true) = (weights.as_slice(), weights.len() > 1) {
        with_hint(ui, "theme_page.text.weight_hint", |ui| look.stepped(ui, t("theme_page.text.weight"), &mut text.weight, *lightest..=*heaviest, 100.0));
    } else {
        look.note(ui, t("theme_page.text.one_weight"));
    }
    with_hint(ui, "theme_page.text.letters_hint", |ui| look.percent(ui, t("theme_page.text.letters"), &mut text.letters, TextLook::LETTERS));
    with_hint(ui, "theme_page.text.lines_hint", |ui| look.percent(ui, t("theme_page.text.lines"), &mut text.lines, TextLook::LINES));
}

/// The app's own font, then every one installed on this computer, A to Z, with a search. The one pressed,
/// if another.
fn choices(ui: &mut egui::Ui, theme: &Theme, chosen: &str, reduce: bool) -> Option<String> {
    ui.set_min_width(280.0);
    let id = Id::unique("theme_font_search");
    let mut typed: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    ui.add(egui::TextEdit::singleline(&mut typed).touch(ui).hint_text(t("theme_page.text.font_search")).desired_width(f32::INFINITY)).hint("theme_page.text.font_search_hint");
    let wanted = typed.trim().to_lowercase();
    ui.data_mut(|d| d.insert_temp(id, typed));
    let mut names = vec![String::new()];
    names.extend(fonts::installed());
    names.retain(|n| wanted.split_whitespace().all(|w| if n.is_empty() { t("theme_page.text.font_own").to_lowercase().contains(w) } else { n.to_lowercase().contains(w) }));
    let mut picked = None;
    let tall = theme.row_height.max(widgets::touch::min(ui).y).max(24.0);
    let area = ScrollArea::vertical().id_salt("theme_fonts").max_height(LIST).auto_shrink([false, true]);
    // A finger's flick keeps the list going (widgets/fling.rs).
    widgets::fling::vertical(ui, "theme_fonts", reduce, area, |ui| {
        for name in &names {
            let on = name == chosen;
            let words = if name.is_empty() { t("theme_page.text.font_own") } else { name.as_str() };
            let words = RichText::new(words).size(theme.font_size_body).color(if on { theme.text_on_accent() } else { theme.text_primary() });
            let row = egui::Button::selectable(on, words).min_size(egui::vec2(ui.available_width(), tall));
            // hint-exempt: a font's own name says it, and a hint would lie over the list
            if ui.add(row).clicked() {
                picked = (!on).then(|| name.clone());
            }
        }
    });
    if names.is_empty() {
        ui.label(RichText::new(t("theme_page.text.font_none")).size(theme.font_size_small).color(theme.text_muted()));
    }
    picked
}

fn border(ui: &mut egui::Ui, theme: &Theme, look: &Look, text: &mut TextLook) {
    heading(ui, theme, t("theme_page.icons.look.border"));
    with_hint(ui, "theme_page.text.border_hint", |ui| look.stepped(ui, t("theme_page.icons.look.border_width"), &mut text.border, TextLook::BORDER, 0.5));
    with_hint(ui, "theme_page.text.border_color_hint", |ui| look.named_color(ui, t("theme_page.icons.look.border_color"), &mut text.border_color));
}

fn shadow(ui: &mut egui::Ui, theme: &Theme, look: &Look, text: &mut TextLook) {
    heading(ui, theme, t("theme_page.icons.look.shadow"));
    with_hint(ui, "theme_page.icons.look.shadow_x_hint", |ui| look.stepped(ui, t("theme_page.icons.look.shadow_x"), &mut text.shadow_x, TextLook::SHADOW, 1.0));
    with_hint(ui, "theme_page.icons.look.shadow_y_hint", |ui| look.stepped(ui, t("theme_page.icons.look.shadow_y"), &mut text.shadow_y, TextLook::SHADOW, 1.0));
    with_hint(ui, "theme_page.text.shadow_blur_hint", |ui| look.stepped(ui, t("theme_page.icons.look.shadow_blur"), &mut text.shadow_blur, TextLook::BLUR, 1.0));
    with_hint(ui, "theme_page.icons.look.shadow_color_hint", |ui| look.named_color(ui, t("theme_page.icons.look.shadow_color"), &mut text.shadow_color));
}

/// Words of each kind: a title, a heading, a text long enough to take several lines, small words, a link,
/// and the letters of codes and addresses.
fn sample(ui: &mut egui::Ui, theme: &Theme) {
    let line = |ui: &mut egui::Ui, words: RichText| ui.add(egui::Label::new(words).wrap());
    line(ui, RichText::new(t("theme_page.text.sample_title")).size(theme.font_size_title).strong().color(theme.text_primary()));
    line(ui, RichText::new(t("theme_page.text.sample_heading")).size(theme.font_size_heading).strong().color(theme.accent()));
    line(ui, RichText::new(t("theme_page.text.sample_words")).size(theme.font_size_body).color(theme.text_secondary()));
    line(ui, RichText::new(t("theme_page.text.sample_small")).size(theme.font_size_small).color(theme.text_muted()));
    line(ui, RichText::new("0O 1lI 5S 8B  a3f9 77c2 e01d").size(theme.font_size_body).family(FontFamily::Monospace).color(theme.text_primary())); // i18n-exempt: letters and digits easily confused
    ui.horizontal_wrapped(|ui| {
        Button::primary(t("theme_page.controls.bench_primary")).hint("theme_page.controls.bench_primary_hint").show(ui, theme);
        Button::secondary(t("theme_page.controls.bench_secondary")).hint("theme_page.controls.bench_secondary_hint").show(ui, theme);
    });
}

/// How large each kind of words is; first the whole app's size, 100% to 200% (gui/font_size.rs), the row
/// Settings > Look and language has too.
fn sizes(ui: &mut egui::Ui, look: &Look, theme: &mut Theme, state: &mut GuiState) -> bool {
    if crate::gui::font_size::setting_row(ui, theme, &mut state.prefs.settings.font_size) {
        state.prefs.settings_dirty = true;
    }
    let mut changed = look.slider(ui, t("theme_page.text.size.title"), &mut theme.font_size_title, size("font_size_title"));
    changed |= look.slider(ui, t("theme_page.text.size.heading"), &mut theme.font_size_heading, size("font_size_heading"));
    changed |= look.slider(ui, t("theme_page.text.size.body"), &mut theme.font_size_body, size("font_size_body"));
    changed |= look.slider(ui, t("theme_page.text.size.small"), &mut theme.font_size_small, size("font_size_small"));
    changed |= look.slider(ui, t("theme_page.text.size.chat_name"), &mut theme.name_size, size("name_size"));
    changed |= look.slider(ui, t("theme_page.text.size.chat_body"), &mut theme.body_size, size("body_size"));
    changed |= look.slider(ui, t("theme_page.text.size.chat_small"), &mut theme.small_size, size("small_size"));
    changed |= look.slider(ui, t("theme_page.text.size.section"), &mut theme.heading_size, size("heading_size"));
    changed |= look.slider(ui, t("theme_page.text.size.amount"), &mut theme.title_size, size("title_size"));
    changed
}
