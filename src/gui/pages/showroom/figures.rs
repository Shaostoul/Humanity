//! WHOSE FIGURE (operator, 2027-01-01: "Is there some way we could switch bodies on the fly to see how they look compared to each
//! other in-game?"). A row of buttons under Body: the figure people have and those of other makers (the group "figure" of
//! data/characters/details.ron; docs/design/bodies-from-bones.md, "The body people have, and how it is swapped"). A press shows
//! that one at once, with the same face, hair, clothes, pose and light, and a key goes back and forth between the last two. It
//! only looks: the look keeps its own until "Keep this body" is pressed. For adults' bodies only, as the sizes of a chest are.

use egui::{Context, RichText};
use humanity_core::i18n::{t, t_dyn, tf};
use humanity_core::input::bindings::GameAction;
use humanity_core::player_look::{figure_of, grown_up, with_figure, FIGURE};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;

/// Which figure is looked at on the page. Never saved.
#[derive(Debug, Clone, Default)]
pub struct Looked {
    /// A figure's id, "" for the one people have; None: the look's own.
    at: Option<String>,
    /// The one before it.
    before: Option<String>,
}

impl Looked {
    pub fn at(&self) -> Option<&str> {
        self.at.as_deref()
    }

    /// Look at `id` where `seen` was looked at.
    fn go(&mut self, id: &str, seen: &str) {
        if id != seen {
            self.before = Some(seen.to_string());
        }
        self.at = Some(id.to_string());
    }
}

/// THE BARE FORM (2027-01-01; the operator: "I really just want to make sure the base model is good because them everything off of that can look
/// good"): the figure as a sculptor's study, smooth, in one matt clay colour, with nothing on and no hair, standing, walking or sitting.
/// An adult's alone. Never saved, and no part of the look.
#[derive(Debug, Clone, Copy, Default)]
pub struct Study {
    pub clay: bool,
    pub stance: Stance,
}

/// What the figure on the page does on its spot.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Stance {
    #[default]
    Stands,
    Walks,
    Sits,
}

impl Stance {
    const ALL: [(Self, &'static str); 3] = [(Self::Stands, "characters.stance_stands"), (Self::Walks, "characters.stance_walks"), (Self::Sits, "characters.stance_sits")];

    /// Its clip (data/characters/clips.ron); None: as everybody stands.
    pub fn clip(self) -> Option<&'static str> {
        match self {
            Self::Stands => None,
            Self::Walks => Some("walk"),
            Self::Sits => Some("sit_idle"),
        }
    }
}

/// The figures there are for the look's body: a maker's first, then the one people have (""), then the rest. Nothing for somebody who looks
/// younger than an adult.
fn figures(state: &GuiState) -> Vec<String> {
    let app = &state.player.appearance;
    let c = &state.player.characters;
    let blocks = c.detail_sliders.get(&app.body_type).or_else(|| c.detail_sliders.values().next());
    let mut ids: Vec<String> = blocks.into_iter().flatten().filter(|b| b.group == FIGURE).flat_map(|b| &b.sliders).map(|s| s.id.clone()).collect();
    if ids.is_empty() || !grown_up(&app.body_type, &app.skin_age, app.height_scale, &app.detail) {
        return Vec::new();
    }
    ids.insert(1, String::new());
    ids
}

/// The one on the page now.
fn seen(state: &GuiState) -> String {
    state.build.edit_look.figure().unwrap_or(figure_of(&state.player.appearance.detail)).to_string()
}

/// The key: to the one looked at before, or to the next.
pub(super) fn key(ctx: &Context, state: &mut GuiState) {
    let keys = &state.prefs.keybinds;
    if !ctx.input(|i| i.events.iter().any(|e| keys.egui_pressed(GameAction::CompareBodies, e))) || ctx.text_edit_focused() {
        return;
    }
    let (all, seen) = (figures(state), seen(state));
    let next = all.iter().position(|id| *id == seen).map_or(0, |k| (k + 1) % all.len().max(1));
    let looked = &mut state.build.edit_look.looked;
    if let Some(to) = looked.before.clone().filter(|b| *b != seen && all.contains(b)).or_else(|| all.get(next).cloned()) {
        looked.go(&to, &seen);
    }
}

pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let all = figures(state);
    if all.is_empty() {
        return;
    }
    let (seen, own) = (seen(state), figure_of(&state.player.appearance.detail).to_string());
    let word = |id: &str| if id.is_empty() { "characters.figure_now".to_string() } else { format!("characters.detail_{id}") };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("characters.figure")).color(theme.text_secondary())).hint("characters.figure_hint");
        for id in &all {
            if ui.selectable_label(seen == *id, t_dyn(&word(id))).hint_dyn(&format!("{}_hint", word(id))).clicked() {
                state.build.edit_look.looked.go(id, &seen);
            }
        }
    });
    // Under the row always as much room, whether one looks at another body or not: whoever flips between them has the sliders below stand still.
    let small = |words: String| RichText::new(words).size(theme.font_size_small).color(theme.text_muted());
    let (looking, wide) = (seen != own, ui.available_width());
    let words = [t("characters.figure_looking").to_string(), tf("characters.figure_key", &[("key", &state.prefs.keybinds.key_words(GameAction::CompareBodies))])];
    let tall = |w: &String| egui::WidgetText::from(small(w.clone())).into_galley(ui, Some(egui::TextWrapMode::Wrap), wide, egui::TextStyle::Body).size().y;
    let tall = words.iter().map(tall).fold(0.0, f32::max);
    ui.allocate_ui_with_layout(egui::vec2(wide, tall), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_min_height(tall);
        ui.add(egui::Label::new(small(words[usize::from(!looking)].clone())).wrap());
    });
    let keep = ui.scope(|ui| {
        if !looking {
            // (Neither painted nor pressable, and its room stays.)
            ui.set_invisible();
        }
        widgets::Button::secondary(t("characters.figure_keep")).hint("characters.figure_keep_hint").show(ui, theme)
    });
    if looking && keep.inner {
        state.player.appearance.detail = with_figure(&state.player.appearance.detail, &seen);
        state.player.appearance_dirty = true;
    }
    let study = &mut state.build.edit_look.study;
    widgets::with_hint(ui, "characters.bare_form_hint", |ui| widgets::toggle(ui, theme, t("characters.bare_form"), &mut study.clay));
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("characters.stance")).color(theme.text_secondary())).hint("characters.stance_hint");
        for (stance, word) in Stance::ALL {
            if ui.selectable_label(study.stance == stance, t_dyn(word)).hint_dyn(&format!("{word}_hint")).clicked() {
                study.stance = stance;
            }
        }
    });
}
