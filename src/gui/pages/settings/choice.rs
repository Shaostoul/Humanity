//! ONE CHOICE FOR ALL OF GRAPHICS, AT THE TOP (2027-01-01, docs/design/settings-page.md, section 7): Smooth, Balanced,
//! Beautiful, each with a picture, and My own, which lights up by itself when somebody changes a setting below. What each
//! sets is data (data/gui/graphics_presets.json, the presets with a picture; gui/graphics_presets.rs); somebody's own mix
//! is put by when they press another, and comes back when they press My own. "Measure here" says how many frames a second each
//! gives on this computer, and puts the person's own world on the cards (gui/choice_measure.rs).

use egui::{CornerRadius, Painter, Pos2, Rect, Stroke, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn, tf};

use crate::gui::graphics_presets as presets;
use crate::gui::theme::Theme;
use crate::gui::widgets::lively::{self, Picture};
use crate::gui::widgets::button::Button;
use crate::gui::widgets::picture_cards::{self, Card};
use crate::gui::GuiState;

/// How wide a card is at least, on a computer and on a phone, and at most, in points.
const LEAST: f32 = 200.0;
const LEAST_PHONE: f32 = 140.0;
const MOST: f32 = 300.0;

/// False while the choices are being measured: the settings change by themselves then, and none is to be pressed.
pub(super) fn draw_choice(ui: &mut Ui, theme: &Theme, state: &mut GuiState) -> bool {
    let all = presets::all();
    let choices = presets::choices(&all);
    let own = choices.len();
    let mut chosen = presets::chosen(state, &all).unwrap_or(own);
    let own_says = if chosen == own {
        t("graphics.overall_says.own")
    } else if state.prefs.settings.best.on || !state.prefs.settings.graphics_own.is_empty() {
        t("graphics.overall_says.own_kept")
    } else {
        t("graphics.overall_says.own_none")
    };
    let sliders = |p: &Painter, r: Rect| own_mix(p, r, theme);
    let measure = &state.prefs.settings.preview.measure;
    let here: Vec<_> = choices.iter().map(|p| measure.of(&p.id).cloned()).collect();
    let trying = measure.at;
    let pictures: Vec<Picture> = choices
        .iter()
        .zip(&here)
        .map(|(p, here)| match here.as_ref().and_then(|r| r.picture) {
            Some((id, size)) => Picture::Texture(id, size),
            None => lively::shipped(&mut state.chat.image_cache, &format!("gui/pictures/{}", p.picture)),
        })
        .collect();
    let speeds: Vec<String> = here.iter().map(|r| r.as_ref().map_or_else(String::new, |r| tf("graphics.measure.speed", &[("n", &r.frames_a_second)]))).collect();
    let mut cards: Vec<Card> = choices
        .iter()
        .zip(&pictures)
        .zip(&speeds)
        .map(|((p, picture), speed)| Card {
            picture: *picture,
            name: t_dyn(&format!("graphics.overall.{}", p.id)),
            note: t_dyn(&format!("graphics.overall_says.{}", p.id)),
            tag: "",
            cost: speed,
        })
        .collect();
    cards.push(Card { picture: Picture::Painted(&sliders), name: t("graphics.overall.own"), note: own_says, tag: "", cost: "" });
    let least = if ui.available_width() < 3.0 * LEAST { LEAST_PHONE } else { LEAST };
    let pressed = picture_cards::show(ui, theme, "graphics_overall", least, MOST, &cards, &mut chosen);
    if pressed && trying.is_none() {
        match choices.get(chosen) {
            Some(p) => presets::choose(state, p),
            None => drop(presets::choose_own(state)),
        }
    }
    ui.add_space(theme.spacing_sm);
    ui.horizontal_wrapped(|ui| measure_row(ui, theme, state, &choices));
    trying.is_none()
}

/// "Measure here", and one line: that it has not been done, which choice has its turn, or where the numbers are from.
fn measure_row(ui: &mut Ui, theme: &Theme, state: &mut GuiState, choices: &[&presets::GraphicsPreset]) {
    let across = (MOST * ui.ctx().pixels_per_point()).round() as u32;
    let preview = &mut state.prefs.settings.preview;
    let (can, measure) = (preview.can, &mut preview.measure);
    measure.seen = true;
    let said = match measure.at {
        Some(at) => {
            if Button::secondary(t("graphics.measure.stop")).hint("graphics.measure.stop_hint").show(ui, theme) {
                measure.stop = true;
            }
            let name = choices.get(at).map_or("", |p| t_dyn(&format!("graphics.overall.{}", p.id)));
            tf("graphics.measure.trying", &[("name", &name), ("n", &(at + 1)), ("all", &choices.len())])
        }
        None => {
            if Button::secondary(t("graphics.measure.start")).hint("graphics.measure.start_hint").disabled(!can).show(ui, theme) {
                measure.start = Some(across);
            }
            let key = match (measure.read.is_empty(), can) {
                (false, _) => "graphics.measure.done",
                (true, true) => "graphics.measure.not_yet",
                (true, false) => "graphics.measure.no_world",
            };
            t_dyn(key).to_string()
        }
    };
    ui.label(egui::RichText::new(said).size(theme.font_size_body).color(theme.text_secondary()));
}

/// My own: a few sliders, each where somebody left it.
fn own_mix(painter: &Painter, r: Rect, theme: &Theme) {
    painter.rect_filled(r, CornerRadius::ZERO, theme.bg_secondary());
    let wide = r.width() * 0.64;
    let knob = (r.height() * 0.055).max(3.0);
    for (row, at) in [0.72_f32, 0.35, 0.58, 0.2].into_iter().enumerate() {
        let y = r.top() + r.height() * (0.22 + 0.19 * row as f32);
        let from = Pos2::new(r.center().x - wide / 2.0, y);
        let (here, to) = (from + Vec2::new(wide * at, 0.0), from + Vec2::new(wide, 0.0));
        painter.line_segment([from, to], Stroke::new(knob * 0.5, theme.border()));
        painter.line_segment([from, here], Stroke::new(knob * 0.5, theme.accent()));
        painter.circle(here, knob, theme.accent(), Stroke::new(knob * 0.35, theme.text_on_accent()));
    }
}
