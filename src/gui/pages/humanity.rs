//! Humanity: what the **H** button opens, the Humanity row's hub (2026-12-17). One card per page of
//! the row, from `data/humanity/cards.json`: Mission, Governance, Laws, Rules, the Directory,
//! Donate, the Roadmap, the Devlog and the Humanity Accord. Each card says what its page is for and
//! opens it as a step from here (Escape comes back).
//!
//! Until 2026-12-17 this page was the Mission Dashboard, which is now the Mission page
//! (mission.rs). The website's twin is web/pages/humanity.html with humanity-app.js, reading the
//! same file (tests/page_parity_lint.rs holds both to it). A rung of the Humanity overview
//! (docs/design/navigation.md section 8), whose You, Your character and Us bands come later: the
//! cards are the part that exists today.

use egui::{CornerRadius, RichText, ScrollArea, Sense, Vec2};
use serde::Deserialize;
use std::sync::Arc;

use crate::gui::kept_json::KeptJson;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::{GuiPage, GuiState, How};
use humanity_core::i18n::{t, t_dyn};

/// One card: its words by key, and what it opens.
#[derive(Debug, Clone, Deserialize)]
pub struct Card {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub hint: String,
    /// The desktop page it opens, by its id (dispatch.rs `page_id`).
    #[serde(default)]
    pub page: Option<String>,
    /// Or the Library page it opens there.
    #[serde(default)]
    pub library: Option<String>,
    /// The website's address for it (humanity-app.js opens this one).
    pub web: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct Cards {
    #[serde(default)]
    pub cards: Vec<Card>,
}

/// Where a card goes on the desktop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opens {
    Page(GuiPage),
    Library(String),
}

/// A card's destination: its page when the id names one, else its Library page; None when it
/// names neither (the card is not drawn, and the page test fails).
pub fn opens(card: &Card) -> Option<Opens> {
    if let Some(id) = &card.page {
        return crate::gui::dispatch::page_from_id(id).map(Opens::Page);
    }
    card.library.clone().map(Opens::Library)
}

/// The cards, read from `data/humanity/cards.json` again whenever the file changes; empty when it
/// cannot be read.
pub fn cards() -> Arc<Cards> {
    // reuse: site: the parsed cards, kept while the file's modified time matches (`reuse::keeps`,
    // in gui/kept_json.rs); with the switch off the file is read again every time.
    static CARDS: KeptJson<Cards> = KeptJson::new("humanity/cards.json");
    CARDS.get().unwrap_or_default()
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let reduce = state.prefs.settings.reduce_motion; // a finger's flick keeps the page going (widgets/fling.rs)
    let mut press = None;
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
            widgets::fling::vertical(ui, "humanity_page", reduce, ScrollArea::vertical().auto_shrink([false, false]), |ui| body(ui, theme, &mut press));
        })
    });
    match press {
        Some(Opens::Page(page)) => state.go(page, How::From),
        Some(Opens::Library(slug)) => {
            if !super::library::show_doc(state, &slug) {
                log::warn!("Humanity: the Library has no {slug:?} document; opening the Library as it is");
            }
            state.go(GuiPage::Library, How::From);
        }
        None => {}
    }
}

fn body(ui: &mut egui::Ui, theme: &Theme, press: &mut Option<Opens>) {
    // The header: the badge and the row's name, the mission line, what the row holds.
    ui.add_space(theme.spacing_sm);
    ui.horizontal(|ui| {
        let (badge, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
        ui.painter().rect_filled(badge, CornerRadius::same(8), theme.accent());
        widgets::icons::paint_heart(ui.painter(), badge.shrink(8.0), theme.text_on_accent());
        ui.add_space(theme.spacing_sm);
        // The row's name ("Humanity"), not the product's (naming rule 2026-08-16).
        ui.label(RichText::new(t("humanity.title")).size(theme.font_size_title * 1.3).strong().color(theme.text_primary()));
    });
    ui.add_space(theme.spacing_xs);
    ui.label(RichText::new(t("humanity.mission")).size(theme.font_size_heading).strong().color(theme.accent()));
    ui.add_space(theme.spacing_xs);
    widgets::cards::prose(ui, theme, t("page_meta.humanity"), theme.text_secondary());
    ui.add_space(theme.spacing_lg);

    let cards = cards();
    let shown: Vec<(&Card, Opens)> = cards.cards.iter().filter_map(|c| opens(c).map(|o| (c, o))).collect();
    widgets::cards::Grid::new("humanity_cards").min_width(280.0).show(ui, theme, shown.len(), |ui, i| {
        let (card, to) = &shown[i];
        let top = ui.cursor().min;
        ui.label(RichText::new(t_dyn(&card.name)).size(theme.font_size_heading).strong().color(theme.accent()));
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t_dyn(&card.desc)).size(theme.font_size_body).color(theme.text_secondary()));
        // The whole card is the press, as the website's card is one link.
        let rect = egui::Rect::from_min_max(top, egui::pos2(ui.max_rect().right(), ui.min_rect().bottom()));
        let resp = ui
            .interact(rect, ui.scope_id().with(("humanity_card", &card.id)), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .hint_dyn(&card.hint);
        // A click area made by hand has no name of its own: give it the card's, as a link (the
        // website's card is one), or a screen reader announces nothing.
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, t_dyn(&card.name)));
        if resp.hovered() {
            ui.painter().rect_stroke(rect.expand(theme.spacing_xs), CornerRadius::same(4), egui::Stroke::new(1.0, theme.accent()), egui::StrokeKind::Outside);
        }
        if resp.clicked() {
            *press = Some(to.clone());
        }
    });
    ui.add_space(theme.spacing_xl);
}

#[cfg(test)]
#[path = "humanity_tests.rs"]
mod tests;
