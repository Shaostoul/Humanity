//! Home plans opens with the houses themselves (2027-01-01): each plan of `data/homes/plans.json` as a picture from
//! above, its name and one line, before any of the person's own figures. A newcomer met "5 of 7 loops close" first, and
//! read a worksheet. The worksheet (home_loops.rs `draw_outline`) is behind a press now.
//!
//! The pictures are drawn from the files the game builds the houses from (`scripts/gen-home-pictures.js`), and the
//! website shows the same ones (`web/pages/home-app.js`).

use crate::gui::theme::Theme;
use crate::gui::widgets::{cards, drawing};
use egui::{RichText, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn};

/// How high a picture is for its width: a plot of 55 by 34 m and the strip of street before it.
const TALL: f32 = 434.0 / 660.0;

#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct HomePlans {
    pub plans: Vec<HomePlan>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct HomePlan {
    /// A file of `data/homes/shipped/`; the picture is `data/gui/pictures/home_<design>.svg`.
    pub design: String,
    /// Keys of `data/i18n/en.json`.
    pub name: String,
    pub line: String,
}

/// `data/homes/plans.json`, the built-in copy where that cannot be read; without either the page opens with what follows.
pub fn load(data_dir: &std::path::Path) -> HomePlans {
    humanity_core::embedded_data::load_data_or_embedded(data_dir, "homes/plans.json", humanity_core::data_parse::parse_json::<HomePlans>)
        .unwrap_or_else(|e| {
            log::warn!("{e}; the house plans are not shown");
            HomePlans::default()
        })
}

fn plans() -> &'static HomePlans {
    /// reuse: the house plans, read once per run from their data file: data read once per run, not a reuse that can go
    /// stale within it.
    static CACHE: std::sync::OnceLock<HomePlans> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| load(&humanity_core::storage::data_dir()))
}

pub fn draw(ui: &mut Ui, theme: &Theme) {
    let plans = &plans().plans;
    if plans.is_empty() {
        return;
    }
    cards::group_heading(ui, theme, t("home_plans.title"), None);
    ui.label(RichText::new(t("home_plans.line")).size(theme.font_size_body).color(theme.text_secondary()));
    ui.add_space(theme.spacing_sm);
    cards::Grid::new("home_plans").min_width(330.0).max_columns(5).show(ui, theme, plans.len(), |ui, i| {
        let plan = &plans[i];
        let wide = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(wide, wide * TALL), egui::Sense::hover());
        if ui.is_rect_visible(rect) {
            ui.painter().add(drawing::shape(ui.ctx(), rect, &format!("home_{}", plan.design), drawing::Fit::Stand));
        }
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t_dyn(&plan.name)).size(theme.font_size_body).color(theme.text_primary()));
        ui.label(RichText::new(t_dyn(&plan.line)).size(theme.font_size_small).color(theme.text_secondary()));
    });
    ui.add_space(theme.section_gap);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every plan is a house the game builds, has its picture and its words, and the built-in list is the file's.
    #[test]
    fn every_plan_is_a_house_with_a_picture_and_words() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let plans = load(&data).plans;
        assert!(plans.len() >= 5, "{}", plans.len());
        assert_eq!(load(std::path::Path::new("no such folder")).plans.len(), plans.len(), "the built-in copy");
        let ctx = egui::Context::default();
        for p in &plans {
            assert!(data.join(format!("homes/shipped/{}.ron", p.design)).is_file(), "{}", p.design);
            assert!(drawing::drawn(&ctx, &format!("home_{}", p.design), Vec2::new(330.0, 217.0)).is_some(), "{}", p.design);
            for key in [&p.name, &p.line] {
                assert_ne!(t_dyn(key), key.as_str(), "{key} has words");
            }
        }
    }
}
