//! Testing > Controls (2027-01-01, docs/design/ui-system.md, "Lively controls"): every lively control side by side,
//! at work on something harmless, so that they can be judged in one look and tried by hand. What is set here is
//! kept by nobody. The website's twin is /widgets.

use egui::{RichText, Vec2};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::before_after::{self, Side};
use crate::gui::widgets::hint::with_hint;
use crate::gui::widgets::marked_slider::{self, Look, Mark};
use crate::gui::widgets::picture_cards::{self, Card};
use crate::gui::widgets::{lively, shelf};
use crate::gui::GuiState;

/// What the samples stand at, in the context's memory.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Set {
    place: usize,
    scale: f32,
}

impl Default for Set {
    fn default() -> Self {
        Set { place: 0, scale: 100.0 }
    }
}

fn kept_at() -> egui::Id {
    egui::Id::unique("testing_controls")
}

/// A control's name and a line about it, over the control.
fn heading(ui: &mut egui::Ui, theme: &Theme, name: &str, about: &str) {
    shelf::section_heading(ui, theme, name, None);
    ui.label(RichText::new(about).size(theme.font_size_body).color(theme.text_secondary()));
    ui.add_space(theme.spacing_sm);
}

/// The pictures this page shows, for the picture tests, which put them in by hand.
#[cfg(test)]
pub(crate) const PICTURES: [&str; 5] = [
    "gui/pictures/settings/leaf_light/none.webp",
    "gui/pictures/settings/leaf_light/full.webp",
    "gui/pictures/settings/places/garden.webp",
    "gui/pictures/settings/places/street.webp",
    "gui/pictures/settings/places/square.webp",
];

pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let before = ui.ctx().data(|d| d.get_temp::<Set>(kept_at())).unwrap_or_default();
    let mut set = before;
    let pictures = &mut state.chat.image_cache;
    let mut picture = |path: &str| lively::shipped(pictures, &format!("gui/pictures/settings/{path}.webp"));

    heading(ui, theme, t("lively.before_after"), t("lively.before_after_about"));
    let wide = ui.available_width().min(640.0);
    let (now, then) = (t("lively.leaves_now"), t("lively.leaves_then"));
    let (left, right) = (Side { picture: picture("leaf_light/none"), name: now }, Side { picture: picture("leaf_light/full"), name: then });
    with_hint(ui, "lively.before_after_hint", |ui| before_after::show_kept(ui, theme, "testing_leaves", Vec2::new(wide, (wide * 9.0 / 16.0).round()), &left, &right));

    heading(ui, theme, t("lively.cards"), t("lively.cards_about"));
    let cards = [
        Card { picture: picture("places/garden"), name: t("lively.place_garden"), note: t("lively.place_garden_note"), tag: "" },
        Card { picture: picture("places/street"), name: t("lively.place_street"), note: t("lively.place_street_note"), tag: "" },
        Card { picture: picture("places/square"), name: t("lively.place_square"), note: t("lively.place_square_note"), tag: "" },
    ];
    with_hint(ui, "lively.cards_hint", |ui| picture_cards::show(ui, theme, "testing_places", 180.0, 320.0, &cards, &mut set.place));

    heading(ui, theme, t("lively.slider"), t("lively.slider_about"));
    let marks = [50.0, 75.0, 100.0, 150.0, 200.0].map(|at| (at, percent(at)));
    let marks: Vec<Mark> = marks.iter().map(|(at, name)| Mark { at: *at, name }).collect();
    let look = Look { range: 50.0..=200.0, step: 1.0, marks: &marks, best: Some(100.0), say: &percent, width: ui.available_width().min(460.0) };
    with_hint(ui, "lively.slider_hint", |ui| marked_slider::show(ui, theme, "testing_scale", &mut set.scale, &look));

    ui.add_space(theme.spacing_lg);
    ui.label(RichText::new(t("lively.still_note")).size(theme.font_size_small).color(theme.text_muted()));
    if set != before {
        ui.ctx().data_mut(|d| d.insert_temp(kept_at(), set));
    }
}

fn percent(v: f32) -> String {
    tf("lively.percent", &[("n", &format!("{v:.0}"))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::pages::testing;
    use crate::gui::ui_snapshots::{render_page_png, render_page_png_pointer};

    fn frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        for path in PICTURES {
            let key = format!("data:{path}");
            if state.chat.image_cache.get_texture(&key).is_none() {
                let bytes = std::fs::read(data.join(path)).expect("the picture ships");
                state.chat.image_cache.insert_for_test(ctx, &key, &bytes).expect("the picture decodes");
            }
        }
        ctx.data_mut(|d| d.insert_temp(testing::open_half(), 1_usize));
        testing::draw(ctx, theme, state);
    }

    /// Every lively control on Testing > Controls, at rest and with the pointer on one.
    #[test]
    fn snapshot_testing_controls() {
        render_page_png("testing_controls", 1280, 1500, frame);
    }

    #[test]
    fn snapshot_testing_controls_phone() {
        render_page_png("testing_controls_phone", 412, 1800, frame);
    }

    #[test]
    fn snapshot_testing_controls_pointer_card() {
        render_page_png_pointer("testing_controls_pointer_card", 1280, 1500, egui::pos2(640.0, 950.0), frame);
    }

    #[test]
    fn snapshot_testing_controls_pointer_slider() {
        render_page_png_pointer("testing_controls_pointer_slider", 1280, 1500, egui::pos2(520.0, 1290.0), frame);
    }
}
