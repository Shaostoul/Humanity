//! A PAGE WITH NOTHING IN IT YET (2027-01-01): one picture, two sentences (what the page is good for, and that nothing is
//! there) and one thing a person can do about it now. A newcomer pressed Market, Votes and Watch and met a gray line on
//! an empty screen. Never made-up entries that look like real people's.
//!
//! Under them, what the page is for, as icons with a few words, and ONE example, in a broken line and marked as one
//! (`data/gui/empty_pages.json`, by the picture's name; a page not in it shows the picture, the words and the button).
//!
//! The pictures are `data/gui/pictures/page_<name>.svg`, 640 by 300, which the website shows too
//! (`web/shared/empty-page.js`, `.hos-empty` in theme.css).

use super::drawing::{self, Fit};
use super::{cards, icons, Button};
use crate::gui::theme::Theme;
use egui::{Align, RichText, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn};
use std::collections::HashMap;

/// How wide the picture is at most, in lines of body text, and how high for its width.
const WIDE: f32 = 30.0;
const TALL: f32 = 300.0 / 640.0;

#[derive(Debug, Default, serde::Deserialize)]
struct EmptyPages {
    pages: HashMap<String, More>,
}

/// What stands under one page's button. Every text is a key of `data/i18n/en.json`.
#[derive(Debug, serde::Deserialize)]
struct More {
    #[serde(default)]
    title: String,
    #[serde(default)]
    could: Vec<Thing>,
    example: Thing,
}

#[derive(Debug, serde::Deserialize)]
struct Thing {
    icon: String,
    name: String,
    line: String,
    #[serde(default)]
    foot: String,
}

fn load(data_dir: &std::path::Path) -> EmptyPages {
    humanity_core::embedded_data::load_data_or_embedded(data_dir, "gui/empty_pages.json", humanity_core::data_parse::parse_json::<EmptyPages>)
        .unwrap_or_else(|e| {
            log::warn!("{e}; empty pages show their picture alone");
            EmptyPages::default()
        })
}

fn pages() -> &'static EmptyPages {
    /// reuse: what the empty pages say, read once per run from their data file: data read once per run, not a reuse that
    /// can go stale within it.
    static CACHE: std::sync::OnceLock<EmptyPages> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| load(&humanity_core::storage::data_dir()))
}

/// The page's picture (`data/gui/pictures/<picture>.svg`), its two sentences, and the one button: its words and the key
/// of its hint. None where a person can do nothing here yet; the caller then says why. True when it was pressed.
pub fn show(ui: &mut Ui, theme: &Theme, picture: &str, words: &str, button: Option<(&str, &'static str)>) -> bool {
    let wide = ui.available_width().min(theme.font_size_body * WIDE);
    let mut pressed = false;
    ui.add_space(theme.spacing_lg);
    ui.with_layout(egui::Layout::top_down(Align::Center), |ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(wide, wide * TALL), egui::Sense::hover());
        if ui.is_rect_visible(rect) {
            ui.painter().add(drawing::shape(ui.ctx(), rect, picture, Fit::Stand));
        }
        ui.add_space(theme.spacing_md);
        ui.scope(|ui| {
            ui.set_max_width(wide);
            ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
        });
        if let Some((says, hint)) = button {
            ui.add_space(theme.spacing_md);
            pressed = Button::primary(says).hint(hint).show(ui, theme);
        }
    });
    ui.add_space(theme.spacing_lg);
    if let Some(more) = pages().pages.get(picture) {
        show_more(ui, theme, picture, more);
        ui.add_space(theme.spacing_lg);
    }
    pressed
}

/// `add`, in the middle of the page and at most `lines` of body text wide.
fn middle(ui: &mut Ui, theme: &Theme, lines: f32, add: impl FnOnce(&mut Ui)) {
    let all = ui.available_width();
    let wide = all.min(theme.font_size_body * lines);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space((all - wide) / 2.0);
        ui.vertical(|ui| {
            ui.set_width(wide);
            ui.spacing_mut().item_spacing.x = theme.spacing_sm;
            add(ui);
        });
    });
}

fn show_more(ui: &mut Ui, theme: &Theme, page: &str, more: &More) {
    if !more.could.is_empty() {
        middle(ui, theme, WIDE * 2.0, |ui| {
            cards::group_heading(ui, theme, t_dyn(&more.title), None);
            cards::Grid::new(("empty_page", page)).plain().min_width(theme.font_size_body * 11.0).max_columns(4).gap(theme.spacing_md).show(ui, theme, more.could.len(), |ui, i| {
                thing(ui, theme, &more.could[i]);
            });
        });
        ui.add_space(theme.spacing_lg);
    }
    middle(ui, theme, WIDE, |ui| {
        let drawn = egui::Frame::NONE.inner_margin(theme.card_padding).show(ui, |ui| {
            ui.set_width(ui.available_width());
            cards::plain_badge(ui, theme, t("empty_page.example"));
            ui.add_space(theme.spacing_xs);
            thing(ui, theme, &more.example);
        });
        // A broken line: nobody put this up.
        let r = drawn.response.rect;
        let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
        ui.painter().extend(egui::Shape::dashed_line(&corners, egui::Stroke::new(1.0_f32, theme.text_muted()), 6.0, 4.0));
    });
}

/// An icon, and beside it a name and a line; under them the small print, for the example.
fn thing(ui: &mut Ui, theme: &Theme, x: &Thing) {
    let words = |ui: &mut Ui, key: &str, size: f32, color: egui::Color32| {
        ui.add(egui::Label::new(RichText::new(t_dyn(key)).size(size).color(color)).wrap());
    };
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_title), egui::Sense::hover());
        if let Some(icon) = icons::named(&x.icon) {
            icon.paint(ui.painter(), rect, theme.accent());
        }
        ui.vertical(|ui| {
            words(ui, &x.name, theme.font_size_body, theme.text_primary());
            words(ui, &x.line, theme.font_size_small, theme.text_secondary());
            if !x.foot.is_empty() {
                words(ui, &x.foot, theme.font_size_small, theme.text_muted());
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::screen_surface::find_text_in_shapes;

    /// Every picture a page asks for is in the folder and can be drawn, and nothing is past a phone's edge.
    #[test]
    fn a_picture_two_sentences_and_a_button() {
        for name in ["page_market", "page_votes", "page_watch", "page_music"] {
            let ctx = egui::Context::default();
            assert!(drawing::drawn(&ctx, name, Vec2::new(320.0, 150.0)).is_some(), "{name}");
        }
        for width in [380.0_f32, 1200.0] {
            let ctx = crate::gui::headless::context();
            let theme = crate::gui::theme::load_theme();
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(width, 800.0))), ..Default::default() };
            let (words, says) = (t("votes.empty_words"), t("votes.new_proposal"));
            let out = ctx.run_ui(input, |ui| {
                show(ui, &theme, "page_votes", words, Some((says, "votes.toggle_form_hint")));
            });
            let said = find_text_in_shapes(&out.shapes, words).expect("its words").rect;
            let pressed = find_text_in_shapes(&out.shapes, says).expect("its button").rect;
            assert!(said.left() >= 0.0 && said.right() <= width, "{width}: {said:?}");
            assert!(pressed.top() > said.bottom(), "the button is under the words");
            assert!((pressed.center().x - width / 2.0).abs() < 12.0, "{width}: in the middle: {pressed:?}");
        }
    }

    /// What ships: each page has its picture, every icon and every word is there, and each shows what it is for and one
    /// example that says it is one, all of it inside a phone's width.
    #[test]
    fn what_it_is_for_and_one_example_marked_as_one() {
        let shipped = load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        assert_eq!(shipped.pages.len(), 4);
        for (page, more) in &shipped.pages {
            for x in more.could.iter().chain([&more.example]) {
                assert!(icons::named(&x.icon).is_some(), "{page}: {}", x.icon);
            }
            for width in [380.0_f32, 1200.0] {
                let ctx = crate::gui::headless::context();
                let theme = crate::gui::theme::load_theme();
                let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(width, 2000.0))), ..Default::default() };
                let out = ctx.run_ui(input, |ui| show_more(ui, &theme, page, more));
                let keys = more.could.iter().chain([&more.example]).flat_map(|x| [x.name.as_str(), x.line.as_str()]).chain(["empty_page.example", more.example.foot.as_str()]);
                for key in keys {
                    let said = t_dyn(key);
                    assert_ne!(said, key, "{page}: no words for it");
                    let at = find_text_in_shapes(&out.shapes, said).unwrap_or_else(|| panic!("{page} at {width}: {said}")).rect;
                    assert!(at.left() >= 0.0 && at.right() <= width, "{page} at {width}: {said}: {at:?}");
                }
            }
        }
    }
}
