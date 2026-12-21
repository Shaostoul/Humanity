//! PLAY'S MARKET (2026-12-20, docs/design/top-menu-and-game-pages.md section 10, the fourth of Play's
//! pages): trading game items with other players. The operator that day: "I feel like we should
//! incorporate the market already. That way we can start testing trading between players."
//!
//! Under the two-realities rule (docs/design/two-realities.md) game items are Play's and real goods
//! are Life's, so the one Market page that mixed them became two: this page holds the game's trades
//! and sell orders; Life's Market (pages/market.rs) keeps the real listings (Directory, Classifieds).
//! One code path each: the trades are market_trades.rs, the sell orders game_market/orders.rs, and
//! neither is drawn anywhere else.
//!
//! WHAT IT HOLDS, top to bottom:
//! - How a trade works, in a few lines: what two people need (this app, both on the same server, and
//!   a friendship pass or a Trades audience of Anyone), then what they do.
//! - Your trades (`market_trades::draw_band`): the trades in progress as cards, Trade with someone,
//!   and the history folded beneath. An open trade takes the place of what follows until Back
//!   (`market_trades::draw_open_trade`): what they offer, your offer from your backpack, Confirm.
//! - Sell orders (`orders::draw`): find the open orders for an item type, buy from one (the server
//!   keeps only the record), post your own, take it down, and what you bought and sold.
//!
//! TRADES MOVE ITEMS ONLY IN THIS APP: market_trades.rs settles a completed trade into each player's
//! own backpack (`settle_completed`), from the relay pump, whether or not this page is open.

use egui::{RichText, Ui};
use humanity_core::i18n::t;

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;

pub mod orders;

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
            // A finger's flick keeps the page going (widgets/fling.rs).
            let reduce = state.prefs.settings.reduce_motion;
            widgets::fling::vertical(ui, "game_market_page", reduce, egui::ScrollArea::vertical().id_salt("game_market_page").auto_shrink([false, false]), |ui| {
                draw_page(ui, theme, state);
            });
        })
    });
}

fn draw_page(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    widgets::section_header(ui, theme, t("game_market.title"));
    widgets::glossary_note(ui, theme, "game_market.lead");
    ui.add_space(theme.spacing_sm);
    how_to(ui, theme);
    ui.add_space(theme.spacing_sm);
    super::market_trades::draw_band(ui, theme, state);
    ui.separator();
    if super::market_trades::draw_open_trade(ui, theme, state) {
        return;
    }
    orders::draw(ui, theme, state);
}

/// How a trade between two players works: what both need, then the steps. Open at first; one press folds it away.
fn how_to(ui: &mut Ui, theme: &Theme) {
    use crate::gui::widgets::Hint;
    egui::CollapsingHeader::new(RichText::new(t("game_market.how_title")).color(theme.text_primary()).size(theme.font_size_body).strong())
        .id_salt("game_market_how")
        .default_open(true)
        .show(ui, |ui| {
            for key in ["game_market.how_need", "game_market.how_start", "game_market.how_offer", "game_market.how_confirm"] {
                widgets::glossary_words(ui, theme, humanity_core::i18n::t_marked(key), theme.font_size_small, theme.text_secondary());
                ui.add_space(theme.spacing_xs);
            }
        })
        .header_response
        .hint("game_market.how_hint");
}
