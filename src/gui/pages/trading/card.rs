//! TRADING BETWEEN PLAYERS, as Colony's wide `trading` card (docs/design/top-menu-and-game-pages.md
//! section 11): what you carry in the game for what another player carries. The operator, 2026-12-20: "I
//! feel like we should incorporate the market already. That way we can start testing trading between
//! players." It had a page of Play's to itself, called Market, until 2026-12-24, when that place became the
//! Workshop's; Life's Market (pages/market.rs) keeps the real goods, the two-realities rule.
//!
//! WHAT IT HOLDS:
//! - How a trade works, in a few lines: what two people need (this app, both on the same server, and
//!   a friendship pass or a Trades audience of Anyone), then what they do. Folded once you have a trade.
//! - Your trades (`trading::draw_band`): the trades in progress, Trade with someone, and the history.
//! - An open trade (`trading::draw_open_trade`): what they offer, your offer from your backpack,
//!   Confirm. While none is open, the sell orders (`orders::draw`): find the open orders for an item type,
//!   buy from one (the server keeps only the record), post your own, take it down, what you bought and sold.
//!
//! Wide, the trades stand beside the open trade or the sell orders; in a narrow window, above them.
//!
//! TRADES MOVE ITEMS ONLY IN THIS APP: trading.rs settles a completed trade into each player's own
//! backpack (`settle_completed`), from the relay pump, whatever page is open.
//!
//! The website's twin: the same card on /colony (web/pages/colony.html, trading.js).

use egui::{RichText, Ui};
use humanity_core::i18n::{t, t_marked};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;

pub fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    widgets::glossary_note(ui, theme, "trading.lead");
    ui.add_space(theme.spacing_sm);
    // Two columns once each has half of what a page of one column reads at.
    let across = if ui.available_width() >= theme.column_width { 2 } else { 1 };
    ui.columns(across, |cols| {
        let ui = &mut cols[0];
        how_to(ui, theme, state.market.trades.is_empty());
        ui.add_space(theme.spacing_sm);
        super::draw_band(ui, theme, state);
        ui.add_space(theme.spacing_md);
        let ui = &mut cols[1 % across];
        if !super::draw_open_trade(ui, theme, state) {
            super::orders::draw(ui, theme, state);
        }
    });
}

/// How a trade between two players works: what both need, then the steps. Open for someone with no trade yet.
fn how_to(ui: &mut Ui, theme: &Theme, new_to_it: bool) {
    egui::CollapsingHeader::new(RichText::new(t("trading.how_title")).color(theme.text_primary()).size(theme.font_size_body).strong())
        .id_salt("trading_how")
        .default_open(new_to_it)
        .show(ui, |ui| {
            for key in ["trading.how_need", "trading.how_start", "trading.how_offer", "trading.how_confirm"] {
                widgets::glossary_words(ui, theme, t_marked(key), theme.font_size_small, theme.text_secondary());
                ui.add_space(theme.spacing_xs);
            }
        })
        .header_response
        .hint("trading.how_hint");
}
