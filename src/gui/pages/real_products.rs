//! The Market's shelf of real makers' goods (2027-01-01, docs/design/real-products.md): a picture, the size, what fits
//! and a button to the maker's own page. A shelf to look at, never a shop: nothing is bought here and no link pays us.
//! From `data/products/`, which the website reads too (web/pages/real-products.js). What else speaks of a product names
//! it, "<maker>/<id>", and repeats nothing: the dream PC's cases do (wish_parts.rs).

use std::collections::HashMap;
use std::path::Path;

use egui::{RichText, ScrollArea, Vec2};

use humanity_core::embedded_data::load_kept_file_or_embedded;
use humanity_core::i18n::{t, tf};

use super::money::day_words;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cards, drawing};
use crate::gui::{GuiPage, GuiState, How};

/// A drawing of `data/gui/pictures/`, whose it is and under which license.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Picture {
    pub file: String,
    pub by: String,
    pub license: String,
}

/// One more fact: a name, and a text or a length in millimeters.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Fact {
    pub name: String,
    #[serde(default)]
    pub is: String,
    #[serde(default)]
    pub mm: Option<f64>,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub line: String,
    /// One of `data/market/categories.json`.
    pub category: String,
    pub picture: Picture,
    /// Depth, width and height, as its maker says.
    pub mm: [f64; 3],
    #[serde(default)]
    pub grams: Option<f64>,
    #[serde(default)]
    pub facts: Vec<Fact>,
    /// The numbers on its box or label: recalls are matched by them.
    #[serde(default)]
    pub models: Vec<String>,
    /// The maker's own page, and the day it was read.
    pub link: String,
    pub read: String,
    /// Its maker, filled in as the file is read.
    #[serde(skip)]
    pub maker: String,
}

/// Every maker's products, the makers from A to Z.
#[derive(Debug, Clone, Default)]
pub struct Shelf {
    /// By "<maker>/<id>".
    pub products: Vec<(String, Product)>,
    /// The person's language for each English text above that has one.
    pub words: HashMap<String, String>,
}

impl Shelf {
    pub fn product(&self, name: &str) -> Option<&Product> {
        self.products.iter().find(|(n, _)| n == name).map(|(_, p)| p)
    }
}

/// `data/products/makers.json` and the file of each maker it names.
pub fn load(data_dir: &Path) -> Shelf {
    #[derive(serde::Deserialize)]
    struct Makers {
        makers: Vec<String>,
    }
    #[derive(serde::Deserialize)]
    struct Maker {
        maker: String,
        products: Vec<Product>,
    }
    fn read<T: serde::de::DeserializeOwned>(data_dir: &Path, file: &str) -> Option<(T, HashMap<String, String>)> {
        load_kept_file_or_embedded(&data_dir.join(file), file, |bytes| Ok((humanity_core::data_parse::parse_json::<T>(bytes)?, humanity_core::i18n_texts::pairs(file, bytes))))
            .map_err(|e| log::warn!("{e}"))
            .ok()
    }
    let mut shelf = Shelf::default();
    for id in read::<Makers>(data_dir, "products/makers.json").map(|(f, _)| f.makers).unwrap_or_default() {
        let Some((file, words)) = read::<Maker>(data_dir, &format!("products/{id}.json")) else { continue };
        shelf.words.extend(words);
        for mut p in file.products {
            p.maker = file.maker.clone();
            shelf.products.push((format!("{id}/{}", p.id), p));
        }
    }
    shelf
}

/// A length in centimeters, to the millimeter: somebody may buy by it, so 185 mm never becomes 19 cm.
fn cm(mm: f64) -> String {
    (mm.round() / 10.0).to_string()
}

fn words(ui: &mut egui::Ui, text: &str, size: f32, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(size).color(color)).wrap());
}

/// The shelf, of the group chosen at the left.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if let Some((name, model)) = shelf(ui, theme, state) {
        super::stuff::bring(&name, &model);
        state.go(GuiPage::Stuff, How::From);
    }
}

/// Draw it; the name and the number of the product somebody says they own.
fn shelf(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) -> Option<(String, String)> {
    let mut own = None;
    let shelf = &state.market.shelf;
    let said = |text: &str| shelf.words.get(text).cloned().unwrap_or_else(|| text.to_string());
    let group = state.prefs.market_categories.iter().find(|c| c.label == state.market.listing_filter_category).map(|c| c.id.as_str());
    let here: Vec<&Product> = shelf.products.iter().map(|(_, p)| p).filter(|p| group.is_none_or(|g| g == p.category)).collect();
    let (small, body) = (theme.font_size_small, theme.font_size_body);
    let (first, second) = (theme.text_primary(), theme.text_secondary());

    widgets::fling::vertical(ui, "real_products", state.prefs.settings.reduce_motion, ScrollArea::vertical().auto_shrink([false; 2]), |ui| {
        words(ui, t("market.real.title"), theme.font_size_title, first);
        words(ui, t("market.real.line"), body, second);
        ui.add_space(theme.spacing_sm);
        if here.is_empty() {
            words(ui, t("market.real.none"), body, second);
            return;
        }
        cards::Grid::new("real_products_cards").min_width(body * 15.0).max_columns(4).gap(theme.spacing_sm).show(ui, theme, here.len(), |ui, i| {
            let p = here[i];
            let wide = ui.available_width().min(360.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(wide, wide * 342.0 / 360.0), egui::Sense::hover());
            if ui.is_rect_visible(rect) {
                ui.painter().add(drawing::shape(ui.ctx(), rect, &p.picture.file, drawing::Fit::Stand));
            }
            words(ui, &tf("market.real.by", &[("maker", &p.maker)]), small, second);
            words(ui, &p.name, body, first);
            words(ui, &said(&p.line), small, second);
            words(ui, &tf("market.real.size", &[("wide", &cm(p.mm[1])), ("high", &cm(p.mm[2])), ("deep", &cm(p.mm[0]))]), small, second);
            if let Some(g) = p.grams {
                words(ui, &tf("market.real.weight", &[("kg", &format!("{:.1}", g / 1000.0))]), small, second);
            }
            for f in &p.facts {
                let value = f.mm.map_or_else(|| said(&f.is), |mm| tf("market.real.cm", &[("cm", &cm(mm))]));
                words(ui, &tf("market.real.fact", &[("name", &said(&f.name)), ("value", &value)]), small, second);
            }
            if p.picture.by != "HumanityOS" {
                words(ui, &tf("market.real.picture", &[("by", &p.picture.by), ("license", &p.picture.license)]), small, second);
            }
            words(ui, &tf("market.real.read", &[("day", &day_words(&p.read))]), small, theme.text_muted());
            if p.link.starts_with("https://") && widgets::Button::secondary(&tf("market.real.open", &[("maker", &p.maker)])).hint("market.real.open_hint").show(ui, theme) {
                ui.ctx().open_url(egui::OpenUrl::new_tab(&p.link));
            }
            if widgets::Button::secondary(t("market.real.own")).hint("market.real.own_hint").show(ui, theme) {
                own = Some((p.name.clone(), p.models.first().cloned().unwrap_or_default()));
            }
        });
    });
    own
}

#[cfg(test)]
#[path = "real_products_tests.rs"]
mod tests;
