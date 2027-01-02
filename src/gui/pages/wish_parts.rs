//! A wish of the Donate page that opens into its parts (2027-01-01, docs/design/funding.md): what it would change
//! for HumanityOS, each part with why it is that one, its price on the day it was read and one cheaper choice, the
//! cases to pick from, and why it all fits together. So a person sees exactly what is wished for and can say what
//! they would do differently. From `data/donate/parts/<id>.json`, which the website reads too
//! (web/pages/donate-parts.js); the pictures are scripts/gen-pc-pictures.js's.
//!
//! No sum is typed: the page adds the prices. A wish, never a request for parts, and no link pays us.

use egui::{RichText, Vec2};

use humanity_core::i18n::{t, tf};
use humanity_protocol::server_books::{cents, dollars};

use super::money::day_words;
use super::real_products::Product;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cards, drawing, icons};
use crate::gui::DonateGiving;

/// `data/donate/parts/<id>.json`: what one wish is made of.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct WishParts {
    /// The day every price here was read.
    pub read: String,
    /// Of `data/gui/pictures/`, as every `picture` here.
    pub picture: String,
    /// What it comes to; the first stands in big letters and on the wish's card.
    pub sums: Vec<Sum>,
    pub changes: Vec<Change>,
    pub parts: Vec<Part>,
    #[serde(default)]
    pub cases: Vec<Case>,
    #[serde(default)]
    pub checks: Vec<Check>,
    /// What nobody has looked up yet.
    #[serde(default)]
    pub open: String,
}

/// Which of each part's choices a sum takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Take {
    /// As wished.
    Top,
    /// The first of two cheaper choices, where there are two.
    Middle,
    /// The cheapest.
    Least,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Sum {
    pub take: Take,
    pub line: String,
}

/// What having it would change.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Change {
    pub icon: String,
    pub name: String,
    pub line: String,
    #[serde(default)]
    pub link: String,
}

/// A price somebody read, and where.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Price {
    /// Of one. Empty: none was read.
    #[serde(default)]
    pub usd: String,
    #[serde(default = "one")]
    pub count: i64,
    #[serde(default)]
    pub shop: String,
    #[serde(default)]
    pub shop_link: String,
    #[serde(default)]
    pub sold_out: bool,
}

fn one() -> i64 {
    1
}

impl Price {
    /// For all of them, in cents.
    pub fn cents(&self) -> Option<i64> {
        cents(&self.usd).map(|c| c * self.count)
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Part {
    pub picture: String,
    /// "Graphics card".
    pub part: String,
    pub name: String,
    pub why: String,
    /// The maker's own page.
    pub link: String,
    #[serde(flatten)]
    pub price: Price,
    /// One cheaper choice or two, the dearer one first.
    pub less: Vec<Less>,
}

impl Part {
    fn at(&self, take: Take) -> &Price {
        let less = match take {
            Take::Top => None,
            Take::Middle => self.less.first().filter(|_| self.less.len() > 1),
            Take::Least => self.less.last(),
        };
        less.map_or(&self.price, |l| &l.price)
    }
}

/// A cheaper choice.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Less {
    pub name: String,
    pub loses: String,
    #[serde(flatten)]
    pub price: Price,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Case {
    /// On the Market's shelf (real_products.rs), "<maker>/<id>".
    pub product: String,
    pub line: String,
    #[serde(flatten)]
    pub price: Price,
    /// What the shelf says of it, filled in as the file is read.
    #[serde(skip)]
    pub of: Product,
}

/// One thing that was looked up, so that it all fits.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Check {
    pub name: String,
    pub line: String,
    #[serde(default)]
    pub link: String,
}

impl WishParts {
    /// What the parts come to in cents. Cases are apart: one is picked.
    pub fn sum(&self, take: Take) -> i64 {
        self.parts.iter().filter_map(|p| p.at(take).cents()).sum()
    }

    /// The sum in big letters.
    pub fn big(&self) -> i64 {
        self.sum(self.sums.first().map_or(Take::Top, |s| s.take))
    }
}

/// Which wish's parts are open.
fn open_id() -> egui::Id {
    egui::Id::unique("giving_wish_parts")
}

pub fn opened(ctx: &egui::Context) -> Option<String> {
    ctx.data(|d| d.get_temp(open_id()))
}

pub fn set_opened(ctx: &egui::Context, parts: Option<&str>) {
    ctx.data_mut(|d| match parts {
        Some(p) => {
            d.insert_temp(open_id(), p.to_string());
        }
        None => {
            d.remove::<String>(open_id());
        }
    });
}

fn words(ui: &mut egui::Ui, text: &str, size: f32, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(size).color(color)).wrap());
}

fn picture(ui: &mut egui::Ui, name: &str, tall: f32, widest: f32) {
    let wide = ui.available_width().min(widest);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(wide, wide * tall), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().add(drawing::shape(ui.ctx(), rect, name, drawing::Fit::Stand));
    }
    ui.add_space(ui.spacing().item_spacing.y);
}

/// A button that opens `url`, and says so in its hint.
fn link(ui: &mut egui::Ui, theme: &Theme, words: &str, hint: &'static str, url: &str) {
    if !url.is_empty() && widgets::Button::secondary(words).hint(hint).show(ui, theme) {
        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
    }
}

/// The price as the button to the page it was read on, or that there is none yet; beside it the `maker`'s page.
fn price(ui: &mut egui::Ui, theme: &Theme, p: &Price, maker: &str) {
    let all = p.cents();
    if all.is_none() {
        words(ui, t("donate_goal.price_unknown"), theme.font_size_small, theme.text_secondary());
    }
    ui.horizontal_wrapped(|ui| {
        if let Some(all) = all {
            let says = if p.count > 1 {
                tf("wish_parts.price_many", &[("amount", &dollars(all)), ("count", &p.count), ("shop", &p.shop)])
            } else {
                tf("wish_parts.price", &[("amount", &dollars(all)), ("shop", &p.shop)])
            };
            link(ui, theme, &says, "wish_parts.shop_hint", &p.shop_link);
        }
        link(ui, theme, t("wish_parts.maker"), "wish_parts.maker_hint", maker);
    });
    if p.sold_out {
        words(ui, t("wish_parts.sold_out"), theme.font_size_small, theme.text_secondary());
    }
}

/// The opened wish. True when the chat was asked for.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, given: &DonateGiving, name: &str, list: &WishParts) -> bool {
    let said = |text: &str| given.words.get(text).cloned().unwrap_or_else(|| text.to_string());
    let (small, body) = (theme.font_size_small, theme.font_size_body);
    let (first, second) = (theme.text_primary(), theme.text_secondary());
    let mut chat = false;

    words(ui, name, theme.font_size_heading, first);
    ui.add_space(theme.spacing_xs);
    // The picture, and beside it what it would change, what it comes to and the question.
    cards::Grid::new("wish_parts_top").plain().min_width(330.0).max_columns(2).gap(theme.spacing_lg).show(ui, theme, 2, |ui, i| {
        if i == 0 {
            picture(ui, &list.picture, 440.0 / 480.0, 480.0);
            return;
        }
        words(ui, t("wish_parts.changes"), body, first);
        for c in &list.changes {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_title), egui::Sense::hover());
                if let Some(drawn) = icons::named(&c.icon) {
                    drawn.paint(ui.painter(), rect, theme.accent());
                }
                ui.vertical(|ui| {
                    words(ui, &said(&c.name), body, theme.accent());
                    words(ui, &said(&c.line), body, second);
                    link(ui, theme, t("donate_goal.source"), "donate_goal.source_hint", &c.link);
                });
            });
            ui.add_space(theme.spacing_xs);
        }
        for (i, s) in list.sums.iter().enumerate() {
            let (size, color) = if i == 0 { (theme.font_size_heading, theme.accent()) } else { (body, first) };
            words(ui, &tf("wish_parts.sum", &[("amount", &dollars(list.sum(s.take))), ("line", &said(&s.line))]), size, color);
        }
        words(ui, t("wish_parts.sums_line"), small, second);
        words(ui, &tf("wish_parts.read", &[("day", &day_words(&list.read))]), small, second);
        ui.add_space(theme.spacing_sm);
        words(ui, t("wish_parts.ask"), body, first);
        words(ui, t("wish_parts.ask_line"), small, second);
        chat |= widgets::Button::primary(t("wish_parts.ask_button")).hint("wish_parts.ask_hint").show(ui, theme);
    });
    ui.add_space(theme.spacing_md);

    cards::group_heading(ui, theme, t("wish_parts.parts"), None);
    words(ui, t("wish_parts.real"), body, second);
    ui.add_space(theme.spacing_xs);
    cards::Grid::new("wish_parts_parts").min_width(theme.font_size_body * 12.5).max_columns(4).gap(theme.spacing_sm).show(ui, theme, list.parts.len(), |ui, i| {
        let p = &list.parts[i];
        picture(ui, &p.picture, 150.0 / 320.0, 400.0);
        words(ui, &tf("wish_parts.real_part", &[("part", &said(&p.part))]), small, second);
        words(ui, &said(&p.name), body, first);
        words(ui, &said(&p.why), small, second);
        price(ui, theme, &p.price, &p.link);
        for (n, less) in p.less.iter().enumerate() {
            ui.add_space(theme.spacing_xs);
            ui.separator();
            cards::plain_badge(ui, theme, t(if n + 1 < p.less.len() { "wish_parts.middle" } else { "wish_parts.less" }));
            words(ui, &said(&less.name), small, first);
            words(ui, &said(&less.loses), small, second);
            price(ui, theme, &less.price, "");
        }
    });
    ui.add_space(theme.spacing_md);

    if !list.cases.is_empty() {
        cards::group_heading(ui, theme, t("wish_parts.cases"), None);
        words(ui, t("wish_parts.cases_line"), body, second);
        ui.add_space(theme.spacing_xs);
        cards::Grid::new("wish_parts_cases").min_width(theme.font_size_body * 9.75).max_columns(5).gap(theme.spacing_sm).show(ui, theme, list.cases.len(), |ui, i| {
            let c = &list.cases[i];
            picture(ui, &c.of.picture.file, 342.0 / 360.0, 360.0);
            words(ui, t("wish_parts.real_case"), small, second);
            words(ui, &c.of.name, body, first);
            words(ui, &said(&c.line), small, second);
            let cm = |mm: f64| format!("{:.0}", mm / 10.0);
            words(ui, &tf("wish_parts.case_size", &[("wide", &cm(c.of.mm[1])), ("high", &cm(c.of.mm[2])), ("deep", &cm(c.of.mm[0]))]), small, second);
            price(ui, theme, &c.price, &c.of.link);
        });
        ui.add_space(theme.spacing_md);
    }

    if !list.checks.is_empty() {
        cards::group_heading(ui, theme, t("wish_parts.fits"), None);
        cards::Grid::new("wish_parts_checks").min_width(theme.font_size_body * 12.5).max_columns(4).gap(theme.spacing_sm).show(ui, theme, list.checks.len(), |ui, i| {
            let c = &list.checks[i];
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_heading), egui::Sense::hover());
                if let Some(tick) = icons::named("check") {
                    tick.paint(ui.painter(), rect, theme.success());
                }
                words(ui, &said(&c.name), body, first);
            });
            words(ui, &said(&c.line), small, second);
            link(ui, theme, t("donate_goal.source"), "donate_goal.source_hint", &c.link);
        });
        if !list.open.is_empty() {
            words(ui, &said(&list.open), body, second);
        }
    }
    ui.add_space(theme.spacing_sm);
    if widgets::Button::secondary(t("wish_parts.close")).hint("wish_parts.close_hint").show(ui, theme) {
        set_opened(ui.ctx(), None);
    }
    chat
}

#[cfg(test)]
#[path = "wish_parts_tests.rs"]
mod tests;
