//! Vendor modal (v0.747, closure ladder rung 3): the trading post's buy/sell
//! window. Opened from the trading post machine's walk-up card; prices come
//! from data/trade_goods.ron (player pays 1.25x base, receives 0.5x base).
//! A graded good's price is its grade's multiple, capped by what its parts
//! cost at the post (BUG-146, `economy::parts::graded_pay`, the same function
//! a sale settles with, so the listed price is the price paid).
//! Transactions settle in lib.rs's frame bridge via economy::vendor_buy/sell
//! against the ECS inventory + Wallet, so this page only reads GuiState and
//! records intents (the same pattern as every other page).

use egui::{Align2, RichText, ScrollArea};
use std::cell::RefCell;

use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::{widgets, GuiState};
use crate::gui::widgets::window_fit::Fitted as _; // every window fits a phone (2026-11-23)

thread_local! {
    /// false = Buy tab, true = Sell tab.
    static SELL_TAB: RefCell<bool> = const { RefCell::new(false) };
}

/// A price at the post: "14 CR each", or "10 CR a kilogram" for a material.
fn price_words(item_id: &str, price: i64) -> String {
    let key = if humanity_core::amount::in_grams(item_id) { "vendor.price_kg" } else { "vendor.price_each" };
    tf(key, &[("n", &price)])
}

pub fn draw_vendor_modal(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if !state.acting.vendor_open {
        return;
    }
    let mut open_flag = true;
    let mut sell_tab = SELL_TAB.with(|t| *t.borrow());
    // A full-screen popup over the world (gui/layers.rs): a click beside it, Back and Escape close it.
    let shade = crate::gui::layers::shade(ctx, egui::Id::unique("Trading post"), crate::gui::layers::Close::Any, Theme::c32(&theme.bg_modal));
    if shade.wants_close() {
        state.acting.vendor_open = false;
        state.acting.vendor_status.clear();
        return;
    }
    let window = crate::gui::layers::window(ctx, egui::Id::unique("Trading post"), "Trading post", crate::gui::layers::Layer::PopupWindow)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .fixed_size(egui::Vec2::new(460.0, 420.0))
        .frame(egui::Frame::window(&ctx.global_style()).fill(theme.bg_card()))
        .open(&mut open_flag)
        .show_fitted(ctx, |ui| {
            // Wallet + status header.
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} CR", state.market.wallet_credits))
                        .size(theme.font_size_heading)
                        .strong()
                        .color(theme.accent()),
                );
                ui.label(
                    RichText::new("buy 125% of base · sell 50% of base")
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
            });
            if !state.acting.vendor_status.is_empty() {
                ui.label(
                    RichText::new(&state.acting.vendor_status)
                        .size(theme.font_size_small)
                        .color(theme.text_secondary()),
                );
            }
            ui.add_space(theme.spacing_xs);
            ui.horizontal(|ui| {
                if ui.selectable_label(!sell_tab, "Buy").clicked() {
                    sell_tab = false;
                }
                if ui.selectable_label(sell_tab, "Sell").clicked() {
                    sell_tab = true;
                }
            });
            ui.separator();

            if sell_tab {
                // SELL: backpack items the vendor trades, at the receive price.
                // Each stack at its grade's price (2026-09-26), capped above
                // standard by what its parts cost here (BUG-146); defective
                // goods are listed with no price and cannot be sold.
                let sellable: Vec<(String, String, u32, i64, u8)> = state
                    .world.inventory_items
                    .iter()
                    .flatten()
                    .filter_map(|it| {
                        state.acting.vendor_goods.iter().find(|g| g.id == it.item_id).map(|g| {
                            // Food's grade byte is a dish's state, never a craft grade (cooking rung 1).
                            let grade = humanity_systems::cooking::craft_grade(&it.item_id, it.quality);
                            let m = state.world_dev.quality_levels.price_multiplier(grade);
                            let price = humanity_systems::economy::parts::graded_pay(g.sell_price, g.parts_price, m).unwrap_or(0);
                            let name = match state.world_dev.quality_levels.name(grade) {
                                Some(grade) => format!("{} ({grade})", it.name),
                                None => it.name.clone(),
                            };
                            (it.item_id.clone(), name, it.quantity, price, it.quality)
                        })
                    })
                    .collect();
                // Why a fine piece fetches less than its grade's multiple
                // here: said where the prices are, not left to a guide.
                ui.label(
                    RichText::new(
                        "A better grade fetches more, but never more than its parts cost at this post. Other players may pay more on the Trade page.",
                    )
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
                );
                ScrollArea::vertical().id_salt("vendor_sell").show(ui, |ui| {
                    if sellable.is_empty() {
                        ui.label(
                            RichText::new("Nothing in your pack the vendor trades.")
                                .color(theme.text_muted()),
                        );
                    }
                    for (id, name, qty, price, grade) in &sellable {
                        let sellable_grade = state.world_dev.quality_levels.price_multiplier(*grade) > 0.0;
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{name} {}", humanity_core::amount::badge(id, *qty)))
                                    .size(theme.font_size_body)
                                    .color(theme.text_primary()),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if sellable_grade
                                    && widgets::compact_button(ui, theme, "Sell all", widgets::ButtonVariant::Secondary)
                                {
                                    state.acting.pending_vendor_sell = Some((id.clone(), *qty, *grade));
                                }
                                // One, or a round tenth of a pile of material.
                                let some = humanity_core::amount::step(id, *qty);
                                if sellable_grade
                                    && widgets::Button::secondary(&tf("vendor.sell_some", &[("n", &humanity_core::amount::amount(id, some))])).size(widgets::ButtonSize::Small).hint("vendor.sell_some_hint").show(ui, theme)
                                {
                                    state.acting.pending_vendor_sell = Some((id.clone(), some, *grade));
                                }
                                ui.label(
                                    RichText::new(if sellable_grade { price_words(id, *price) } else { t("vendor.not_bought").to_string() })
                                        .size(theme.font_size_small)
                                        .color(theme.text_secondary()),
                                );
                            });
                        });
                    }
                });
            } else {
                // BUY: the vendor catalog at the pay price.
                let goods = state.acting.vendor_goods.clone();
                ScrollArea::vertical().id_salt("vendor_buy").show(ui, |ui| {
                    if goods.is_empty() {
                        ui.label(
                            RichText::new("The vendor has nothing in stock (trade_goods.ron).")
                                .color(theme.text_muted()),
                        );
                    }
                    let mut last_cat = String::new();
                    for g in &goods {
                        if g.category != last_cat {
                            last_cat = g.category.clone();
                            ui.add_space(theme.spacing_xs);
                            ui.label(
                                RichText::new(&g.category)
                                    .size(theme.font_size_small)
                                    .strong()
                                    .color(theme.text_muted()),
                            );
                        }
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&g.name)
                                    .size(theme.font_size_body)
                                    .color(theme.text_primary()),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                // One, or for a material a kilogram and ten.
                                let unit = humanity_core::amount::price_unit(&g.id);
                                let picks: &[u32] = if unit == 1 { &[1] } else { &[10, 1] };
                                for n in picks.iter().map(|k| k * unit) {
                                    if widgets::Button::primary(&tf("vendor.buy_some", &[("n", &humanity_core::amount::amount(&g.id, n))])).size(widgets::ButtonSize::Small).hint("vendor.buy_some_hint").show(ui, theme) {
                                        state.acting.pending_vendor_buy = Some((g.id.clone(), n));
                                    }
                                }
                                ui.label(
                                    RichText::new(price_words(&g.id, g.buy_price))
                                        .size(theme.font_size_small)
                                        .color(theme.text_secondary()),
                                );
                            });
                        });
                    }
                });
            }
        });
    if let Some(w) = window {
        crate::gui::layers::seat(ctx, &shade, w.response.layer_id);
    }
    SELL_TAB.with(|t| *t.borrow_mut() = sell_tab);
    if !open_flag {
        state.acting.vendor_open = false;
        state.acting.vendor_status.clear();
    }
}
