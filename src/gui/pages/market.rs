//! The Market: your trades, then the listings.
//!
//! Top of the center: your trades in progress, where you see them first, with Trade with someone
//! and your trade history folded beneath (`market_trades::draw_band`; the Trade page joined the
//! Market on 2026-11-27, by the flow a person follows rather than as a tab). Below it the listings:
//! left sidebar category filter; center search bar, sort dropdown, listing card grid; detail view on
//! click, with Make an offer (a trade with the seller) beside Message the seller; "Create Listing"
//! form. An open trade takes the place of the listings until Back (`market_trades::draw_open_trade`).

use egui::{Color32, Frame, RichText, CornerRadius, ScrollArea, Vec2};
use crate::gui::{GuiState, GuiListing};
use humanity_core::i18n::{t, t_marked, tf, tn};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::{with_hint, Hint};
use std::cell::RefCell;

// Marketplace categories are loaded from `data/market/categories.json` into
// `GuiState.market_categories` at startup.

/// Sort options for listings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortOrder {
    Newest,
    PriceLowHigh,
    PriceHighLow,
    Relevance,
}

impl SortOrder {
    fn label(self) -> &'static str {
        match self {
            Self::Newest => t("market.sort_newest"),
            Self::PriceLowHigh => t("market.sort_price_low"),
            Self::PriceHighLow => t("market.sort_price_high"),
            Self::Relevance => t("market.sort_relevance"),
        }
    }
}

/// Which half of the Market is showing: the signed provider/offering
/// directory (the Market vision, v0.1141) or the free-form classifieds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MarketTab {
    Directory,
    Classifieds,
}

/// Page-local state for the marketplace.
struct MarketPageState {
    tab: MarketTab,
    sort_order: SortOrder,
    detail_view: bool,
}

impl Default for MarketPageState {
    fn default() -> Self {
        Self {
            tab: MarketTab::Directory,
            sort_order: SortOrder::Newest,
            detail_view: false,
        }
    }
}

fn with_state<R>(f: impl FnOnce(&mut MarketPageState) -> R) -> R {
    thread_local! {
        static STATE: RefCell<MarketPageState> = RefCell::new(MarketPageState::default());
    }
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// Leading numeric value of a free-text price ("12.5 SOL" -> 12.5) for
/// sorting; non-numeric or empty prices sort last.
fn price_num(p: &str) -> f64 {
    let s: String = p
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    s.parse().unwrap_or(f64::MAX)
}

/// Client-generated listing id, unique per publish (same contract as web:
/// the relay stores whatever id the creating client minted).
fn new_listing_id() -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("n{:x}-{:03x}", millis, COUNT.fetch_add(1, Ordering::Relaxed))
}

/// Seller display: profile name when the relay knows it, key prefix otherwise.
fn seller_label(l: &GuiListing) -> String {
    if !l.seller_name.is_empty() {
        l.seller_name.clone()
    } else if l.seller_key.len() > 8 {
        format!("{}...", humanity_core::text::prefix(&l.seller_key, 8))
    } else {
        l.seller_key.clone()
    }
}

/// Background REST fetch of a listing's reviews (public read endpoint; same
/// worker-thread + mpsc pattern as Server Settings' federation panel). The
/// review LIST rides REST like web does; creates/deletes ride the WS.
fn spawn_reviews_fetch(state: &mut GuiState, listing_id: &str) {
    let base = state.servers.server_url.trim_end_matches('/').to_string();
    let id = listing_id.to_string();
    let (tx, rx) = std::sync::mpsc::channel();
    state.market.listing_reviews_rx = Some(rx);
    state.market.listing_reviews_for = listing_id.to_string();
    state.market.listing_reviews.clear();
    state.market.listing_reviews_avg = 0.0;
    state.market.listing_reviews_count = 0;
    std::thread::spawn(move || {
        let fetch = || -> Result<(Vec<crate::gui::GuiReview>, f32, i64), String> {
            let body = crate::net::http::get(&format!("{base}/api/listings/{id}/reviews"))
                .call()
                .map_err(|e| format!("reviews: {e}"))?
                .into_body().read_to_string()
                .map_err(|e| format!("read: {e}"))?;
            let val: serde_json::Value =
                serde_json::from_str(&body).map_err(|e| format!("parse: {e}"))?;
            let rows = val
                .get("reviews")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().map(crate::gui::GuiReview::from_relay_json).collect())
                .unwrap_or_default();
            let avg = val.get("avg_rating").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let count = val.get("review_count").and_then(|v| v.as_i64()).unwrap_or(0);
            Ok((rows, avg, count))
        };
        let _ = tx.send(fetch());
    });
}

/// Categorical badge palette for the need-shaped vocabulary in
/// `data/market/categories.json`. Keyed by lowercase id; display labels pass
/// through `to_ascii_lowercase` so classifieds (which store labels) share it.
pub(crate) fn category_color(category: &str) -> Color32 {
    match category.to_ascii_lowercase().as_str() {
        "food" => Color32::from_rgb(60, 150, 60), // theme-exempt: categorical badge palette (green), category identity not a success state
        "water" => Color32::from_rgb(60, 145, 175), // theme-exempt: categorical badge palette (teal), no semantic token exists for it
        "shelter" => Color32::from_rgb(139, 119, 101), // theme-exempt: categorical badge palette (earth brown), no semantic token exists for it
        "energy" => Color32::from_rgb(180, 140, 50), // theme-exempt: categorical badge palette (amber), category identity not a warning state
        "health" => Color32::from_rgb(190, 85, 110), // theme-exempt: categorical badge palette (rose), category identity not a danger state
        "care" => Color32::from_rgb(200, 120, 160), // theme-exempt: categorical badge palette (pink), no semantic token exists for it
        "clothing" => Color32::from_rgb(150, 110, 190), // theme-exempt: categorical badge palette (violet), no semantic token exists for it
        "tools" => Color32::from_rgb(70, 130, 180), // theme-exempt: categorical badge palette (steel blue), no semantic token exists for it
        "materials" => Color32::from_rgb(160, 130, 85), // theme-exempt: categorical badge palette (tan), must stay distinct from the Shelter brown
        "repair" => Color32::from_rgb(205, 125, 60), // theme-exempt: categorical badge palette (orange), no semantic token exists for it
        "transport" => Color32::from_rgb(140, 80, 160), // theme-exempt: categorical badge palette (purple), no semantic token exists for it
        "growing" => Color32::from_rgb(110, 170, 80), // theme-exempt: categorical badge palette (leaf green), must stay distinct from the Food green
        "education" => Color32::from_rgb(90, 100, 200), // theme-exempt: categorical badge palette (indigo), no semantic token exists for it
        "communication" => Color32::from_rgb(50, 150, 200), // theme-exempt: categorical badge palette (cyan blue), must stay distinct from the Tools blue
        "services" => Color32::from_rgb(200, 100, 80), // theme-exempt: categorical badge palette (terracotta), category identity not a danger state
        "emergency" => Color32::from_rgb(210, 70, 60), // theme-exempt: categorical badge palette (signal red), category identity semantics ARE urgency here
        _ => Color32::from_rgb(120, 120, 130), // theme-exempt: categorical badge palette fallback (neutral grey) for unknown/custom categories from data/market/categories.json
    }
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // Live sync with the connected relay (v0.752, ladder rung 5): first view
    // after connect pulls the live list via listing_browse; the lib.rs WS
    // dispatch keeps it current from listing_new/updated/deleted broadcasts.
    // Dropping the connection clears the flag so a reconnect re-syncs.
    let connected = state.chat.ws_client.as_ref().map_or(false, |c| c.is_connected());
    if connected && !state.market.listings_synced {
        if let Some(ws) = &state.chat.ws_client {
            ws.send(&serde_json::json!({"type": "listing_browse"}).to_string());
        }
        state.market.listings_synced = true;
    }
    if !connected {
        state.market.listings_synced = false;
    }

    // Detail view (replaces center panel when viewing a listing)
    let showing_detail = with_state(|ps| ps.detail_view) && state.market.listing_selected.is_some();
    let mut close_detail = false;
    // Deferred action out of the listing borrow below.
    let mut delete_listing_id: Option<String> = None;

    // Reviews fetch lifecycle (v0.755): opening a detail view pulls that
    // listing's reviews over REST; drain the worker when it lands.
    if let Some(rx) = &state.market.listing_reviews_rx {
        match rx.try_recv() {
            Ok(Ok((rows, avg, count))) => {
                state.market.listing_reviews = rows;
                state.market.listing_reviews_avg = avg;
                state.market.listing_reviews_count = count;
                state.market.listing_reviews_rx = None;
            }
            Ok(Err(_)) => {
                // Offline / server missing the route: reviews just stay empty.
                state.market.listing_reviews_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(300));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                state.market.listing_reviews_rx = None;
            }
        }
    }
    if showing_detail {
        let sel_id = state.market.listing_selected.clone().unwrap_or_default();
        if state.market.listing_reviews_for != sel_id && state.market.listing_reviews_rx.is_none() {
            spawn_reviews_fetch(state, &sel_id);
            state.market.review_rating_draft = 5;
            state.market.review_comment_draft.clear();
        }
    }

    // Left sidebar: category filter
    ctx.root_ui(|root| egui::Panel::left("market_categories")
        .min_size(140.0)
        .max_size(170.0)
        .frame(Frame::NONE.fill(theme.bg_sidebar()).inner_margin(10.0))
        .show(root, |ui| {
            ui.label(RichText::new(t("market.categories")).size(theme.font_size_heading).color(theme.text_primary()));
            ui.add_space(theme.spacing_xs);
            ui.separator();
            ui.add_space(theme.spacing_xs);

            let all = t("market.all");
            let mut cat_strs: Vec<&str> = vec![all];
            cat_strs.extend(state.prefs.market_categories.iter().map(|c| c.label.as_str()));
            let active_idx = cat_strs.iter().position(|c| {
                (*c == all && state.market.listing_filter_category.is_empty())
                    || state.market.listing_filter_category == *c
            }).unwrap_or(0);
            if let Some(new_idx) = with_hint(ui, "market.category_hint", |ui| {
                widgets::sidebar_nav(ui, theme, &cat_strs, active_idx)
            }) {
                state.market.listing_filter_category = if new_idx == 0 {
                    String::new()
                } else {
                    cat_strs.get(new_idx).map(|s| s.to_string()).unwrap_or_default()
                };
            }
        }));

    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
        .show(root, |ui| {
            // Your trades first, where you see them (2026-11-27), then the open trade in place of
            // the listings, or the listings.
            super::market_trades::draw_band(ui, theme, state);
            ui.separator();
            if super::market_trades::draw_open_trade(ui, theme, state) {
                return;
            }
            // Tab strip: Directory (signed catalog) | Classifieds (free-form).
            let mut tab = with_state(|ps| ps.tab);
            ui.horizontal(|ui| {
                for (which, label, hint) in [
                    (MarketTab::Directory, t("market.tab_directory"), "market.tab_directory_hint"),
                    (MarketTab::Classifieds, t("market.tab_classifieds"), "market.tab_classifieds_hint"),
                ] {
                    if ui
                        .selectable_label(
                            tab == which,
                            RichText::new(label).size(theme.font_size_body),
                        )
                        .hint(hint)
                        .clicked()
                    {
                        tab = which;
                    }
                }
            });
            with_state(|ps| ps.tab = tab);
            ui.separator();
            ui.add_space(theme.spacing_xs);
            if tab == MarketTab::Directory {
                super::market_directory::draw(ui, theme, state);
            } else if showing_detail {
                // ── Detail view ──
                let sel_id = state.market.listing_selected.clone().unwrap_or_default();
                let my_key = state.profile.profile_public_key.clone();
                // Cloned (small struct) so the reviews/thread UI below can
                // mutate GuiState form fields without fighting the borrow.
                if let Some(listing) = state.market.listings.iter().find(|l| l.id == sel_id).cloned() {
                    ScrollArea::vertical().show(ui, |ui| {
                        // Back button
                        ui.horizontal(|ui| {
                            if widgets::Button::secondary(t("market.back_to_listings"))
                                .hint("market.back_to_listings_hint")
                                .show(ui, theme)
                            {
                                close_detail = true;
                            }
                        });
                        ui.add_space(theme.spacing_sm);

                        ui.label(RichText::new(&listing.title).size(theme.font_size_title).color(theme.accent()));
                        ui.add_space(theme.spacing_xs);

                        // Category badge
                        widgets::badge(ui, theme, &listing.category, category_color(&listing.category));

                        ui.add_space(theme.spacing_md);

                        // Image placeholder
                        let (img_rect, _) = ui.allocate_exact_size(Vec2::new(300.0, 180.0), egui::Sense::hover());
                        ui.painter().rect_filled(img_rect, CornerRadius::same(6), theme.bg_secondary());
                        ui.painter().text(
                            img_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            t("market.no_image"),
                            egui::FontId::proportional(16.0),
                            theme.text_muted(),
                        );

                        ui.add_space(theme.spacing_md);

                        // Price (free text, matching web)
                        let price = if listing.price.is_empty() { t("market.price_on_request") } else { &listing.price };
                        ui.label(RichText::new(price).size(theme.font_size_title).color(theme.accent()));

                        ui.add_space(theme.spacing_sm);

                        // Description
                        widgets::card(ui, theme, |ui| {
                            ui.label(RichText::new(t("market.description")).size(theme.font_size_body).color(theme.text_secondary()));
                            ui.add_space(theme.spacing_xs);
                            let desc = if listing.description.is_empty() { t("market.no_description") } else { &listing.description };
                            ui.label(RichText::new(desc).color(theme.text_primary()));
                        });

                        ui.add_space(theme.spacing_sm);

                        // Seller + trade details
                        widgets::card(ui, theme, |ui| {
                            ui.label(RichText::new(t("market.seller_information")).size(theme.font_size_body).color(theme.text_secondary()));
                            ui.add_space(theme.spacing_xs);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(t("market.seller_label")).color(theme.text_muted()));
                                ui.label(RichText::new(seller_label(&listing)).color(theme.text_primary()));
                            });
                            for (label, value) in [
                                (t("market.condition_label"), &listing.condition),
                                (t("market.payment_label"), &listing.payment_methods),
                                (t("market.location_label"), &listing.location),
                                (t("market.listed_label"), &listing.created_at),
                            ] {
                                if !value.is_empty() {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(label).color(theme.text_muted()));
                                        ui.label(RichText::new(value).color(theme.text_primary()));
                                    });
                                }
                            }
                        });

                        ui.add_space(theme.spacing_md);

                        // ── Reviews (v0.755) ── list rides REST; creates ride
                        // the WS; review_created broadcasts keep it live.
                        ui.add_space(theme.spacing_sm);
                        let mut delete_review_id: Option<i64> = None;
                        widgets::card(ui, theme, |ui| {
                            let header = if state.market.listing_reviews_count > 0 {
                                let avg = format!("{:.1}", state.market.listing_reviews_avg);
                                tf(
                                    "market.reviews_summary",
                                    &[("n", &state.market.listing_reviews_count), ("avg", &avg)],
                                )
                            } else {
                                t("market.reviews").to_string()
                            };
                            ui.label(RichText::new(header).size(theme.font_size_body).color(theme.text_secondary()));
                            ui.add_space(theme.spacing_xs);
                            if state.market.listing_reviews.is_empty() {
                                ui.label(
                                    RichText::new(t("market.no_reviews"))
                                        .color(theme.text_muted())
                                        .size(theme.font_size_small),
                                );
                            }
                            for r in &state.market.listing_reviews {
                                ui.horizontal(|ui| {
                                    let stars = "⭐".repeat(r.rating.clamp(0, 5) as usize);
                                    ui.label(RichText::new(stars).size(theme.font_size_small));
                                    let who = if r.reviewer_name.is_empty() {
                                        if r.reviewer_key.len() > 8 {
                                            format!("{}...", humanity_core::text::prefix(&r.reviewer_key, 8))
                                        } else {
                                            r.reviewer_key.clone()
                                        }
                                    } else {
                                        r.reviewer_name.clone()
                                    };
                                    ui.label(
                                        RichText::new(who)
                                            .color(theme.text_primary())
                                            .size(theme.font_size_small),
                                    );
                                    if r.reviewer_key == my_key
                                        && widgets::Button::secondary(t("common.delete"))
                                            .hint("market.review_delete_hint")
                                            .show(ui, theme)
                                    {
                                        delete_review_id = Some(r.id);
                                    }
                                });
                                if !r.comment.is_empty() {
                                    ui.label(
                                        RichText::new(&r.comment)
                                            .color(theme.text_secondary())
                                            .size(theme.font_size_small),
                                    );
                                }
                            }
                            // Leave a review on someone else's listing.
                            if listing.seller_key != my_key {
                                ui.add_space(theme.spacing_xs);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(t("market.rate_label"))
                                            .color(theme.text_muted())
                                            .size(theme.font_size_small),
                                    );
                                    for i in 1..=5 {
                                        let mark = if state.market.review_rating_draft >= i { "⭐" } else { "·" };
                                        if ui.selectable_label(false, mark).hint("market.rate_star_hint").clicked() {
                                            state.market.review_rating_draft = i;
                                        }
                                    }
                                });
                                ui.horizontal(|ui| {
                                    widgets::emoji::text_box::show(
                                        egui::TextEdit::singleline(&mut state.market.review_comment_draft)
                                            .hint_text(t("market.review_comment"))
                                            .desired_width(220.0)
                                            .layouter(&mut widgets::emoji::text_box::one_line),
                                        ui,
                                    )
                                    .response.response
                                    .hint("market.review_comment_hint");
                                    if widgets::Button::secondary(t("market.submit_review"))
                                        .hint("market.submit_review_hint")
                                        .show(ui, theme)
                                    {
                                        if crate::engine::warnings::holds_own_phrase(state, &[&state.market.review_comment_draft]) {
                                            state.market.listing_status = crate::net::warnings::guard_line().to_string(); // step F's guard
                                        } else if connected {
                                            if let Some(ws) = &state.chat.ws_client {
                                                ws.send(
                                                    &serde_json::json!({
                                                        "type": "review_create",
                                                        "listing_id": listing.id,
                                                        "rating": state.market.review_rating_draft,
                                                        "comment": state.market.review_comment_draft.trim(),
                                                    })
                                                    .to_string(),
                                                );
                                            }
                                            state.market.review_comment_draft.clear();
                                            state.market.listing_status = t("market.review_submitted").to_string();
                                        } else {
                                            state.market.listing_status =
                                                t("market.review_needs_server").to_string();
                                        }
                                    }
                                });
                            }
                        });
                        if let Some(rid) = delete_review_id {
                            if let Some(ws) = &state.chat.ws_client {
                                ws.send(
                                    &serde_json::json!({
                                        "type": "review_delete",
                                        "listing_id": listing.id,
                                        "review_id": rid,
                                    })
                                    .to_string(),
                                );
                            }
                        }

                        // ── Trade (2026-11-27, the Trade page joined the Market) ── an offer
                        // on someone else's listing is a trade request to the seller naming the
                        // listing; the trade opens in place of the listings when the relay sends
                        // it back. With a trade already under way with this seller, open that one.
                        if listing.seller_key != my_key && connected {
                            ui.add_space(theme.spacing_sm);
                            widgets::card(ui, theme, |ui| {
                                match super::market_trades::in_progress_with(state, &listing.seller_key) {
                                    Some(id) => {
                                        ui.label(RichText::new(t("market.trades.with_seller")).color(theme.text_secondary()).size(theme.font_size_small));
                                        if widgets::Button::primary(t("market.trades.open_with_seller"))
                                            .hint("market.trades.open_with_seller_hint")
                                            .show(ui, theme)
                                        {
                                            super::market_trades::open(&id);
                                            close_detail = true;
                                        }
                                    }
                                    None => {
                                        if widgets::Button::primary(t("market.trades.make_offer"))
                                            .hint("market.trades.make_offer_hint")
                                            .show(ui, theme)
                                            && super::market_trades::offer_on_listing(state, &listing.seller_key, &listing.title)
                                        {
                                            close_detail = true;
                                        }
                                    }
                                }
                            });
                        }

                        // ── Contact (2026-08-23) ── the old server-stored
                        // listing thread was plaintext AND broadcast; contact
                        // now rides the sealed-sender E2EE DM system, so the
                        // relay holds no marketplace correspondence at all.
                        ui.add_space(theme.spacing_sm);
                        widgets::card(ui, theme, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(t("market.contact"))
                                        .size(theme.font_size_body)
                                        .color(theme.text_secondary()),
                                );
                                if listing.seller_key != my_key
                                    && connected
                                    && widgets::Button::secondary(t("market.message_seller"))
                                        .hint("market.message_seller_hint")
                                        .show(ui, theme)
                                {
                                    // Open the encrypted DM with the seller,
                                    // prefilled with a listing reference so
                                    // they know what it's about.
                                    crate::gui::pages::chat::open_dm_conversation(
                                        state,
                                        &listing.seller_key,
                                    );
                                    if state.chat.chat_input.trim().is_empty() {
                                        state.chat.chat_input =
                                            tf("market.message_prefill", &[("title", &listing.title)]);
                                    }
                                    state.go(crate::gui::GuiPage::Chat, crate::gui::How::From);
                                }
                            });
                            let hint = if listing.seller_key == my_key {
                                t_marked("market.contact_note_own")
                            } else if connected {
                                t_marked("market.contact_note")
                            } else {
                                t_marked("market.contact_note_offline")
                            };
                            widgets::glossary_words(ui, theme, hint, theme.font_size_small, theme.text_muted());
                        });

                        ui.add_space(theme.spacing_md);

                        // Your own listing can be removed (an offer on someone else's is the
                        // Trade card above).
                        if listing.seller_key == my_key {
                            if widgets::Button::secondary(t("market.delete_listing"))
                                .hint("market.delete_listing_hint")
                                .show(ui, theme)
                            {
                                delete_listing_id = Some(listing.id.clone());
                            }
                        }
                    });
                } else {
                    // The listing vanished (deleted remotely) - fall back.
                    close_detail = true;
                }
            } else {
                // ── Listing grid view ──

                // Header
                ui.horizontal(|ui| {
                    // Heading matches the tab label ("Classifieds"): the word
                    // "Marketplace" inside the Market page named nothing.
                    ui.label(RichText::new(t("market.tab_classifieds")).size(theme.font_size_title).color(theme.text_primary()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::Button::primary(t("market.create_listing_button"))
                            .hint("market.create_listing_hint")
                            .show(ui, theme)
                        {
                            state.market.listing_show_new_form = !state.market.listing_show_new_form;
                        }
                        if connected
                            && widgets::Button::secondary(t("common.refresh"))
                                .hint("market.refresh_listings_hint")
                                .show(ui, theme)
                        {
                            if let Some(ws) = &state.chat.ws_client {
                                ws.send(&serde_json::json!({"type": "listing_browse"}).to_string());
                            }
                        }
                    });
                });
                if !connected {
                    ui.label(
                        RichText::new(t("market.offline"))
                            .color(theme.warning())
                            .size(theme.font_size_small),
                    );
                }
                if !state.market.listing_status.is_empty() {
                    ui.label(
                        RichText::new(&state.market.listing_status)
                            .color(theme.text_secondary())
                            .size(theme.font_size_small),
                    );
                }

                ui.add_space(theme.spacing_sm);

                // Search bar and sort
                with_hint(ui, "market.search_listings_hint", |ui| widgets::search_bar(ui, theme, &mut state.market.listing_search, t("market.search_listings")));
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("market.sort_label")).color(theme.text_secondary()));
                    with_state(|ps| {
                        egui::ComboBox::from_id_salt("listing_sort")
                            .selected_text(ps.sort_order.label())
                            .width(140.0)
                            .show_ui(ui, |ui| {
                                for order in [SortOrder::Newest, SortOrder::PriceLowHigh, SortOrder::PriceHighLow, SortOrder::Relevance] {
                                    if ui
                                        .selectable_label(ps.sort_order == order, order.label())
                                        .hint("market.sort_option_hint")
                                        .clicked()
                                    {
                                        ps.sort_order = order;
                                    }
                                }
                            })
                            .response
                            .hint("market.sort_hint");
                    });
                });

                ui.add_space(theme.spacing_sm);

                // New listing form
                if state.market.listing_show_new_form {
                    widgets::card_with_header(ui, theme, t("market.create_listing"), |ui| {
                        widgets::form_row(ui, theme, t("market.form_title"), |ui| {
                            widgets::emoji::text_box::show(egui::TextEdit::singleline(&mut state.market.listing_new_title).desired_width(280.0).layouter(&mut widgets::emoji::text_box::one_line), ui).response.response
                                .hint("market.form_title_hint");
                        });
                        widgets::form_row(ui, theme, t("market.description"), |ui| {
                            widgets::emoji::text_box::show(egui::TextEdit::multiline(&mut state.market.listing_new_description)
                                .desired_width(280.0)
                                .desired_rows(2)
                                .layouter(&mut widgets::emoji::text_box::lines), ui).response.response
                                .hint("market.form_description_hint");
                        });
                        widgets::form_row(ui, theme, t("market.form_price"), |ui| {
                            ui.add(egui::TextEdit::singleline(&mut state.market.listing_new_price)
                                .hint_text(t("market.price_placeholder"))
                                .desired_width(160.0))
                                .hint("market.form_price_hint");
                        });
                        widgets::form_row(ui, theme, t("market.form_category"), |ui| {
                            let create_cats: Vec<String> =
                                state.prefs.market_categories.iter().map(|c| c.label.clone()).collect();
                            egui::ComboBox::from_id_salt("new_listing_category")
                                .selected_text(if state.market.listing_new_category.is_empty() { t("market.select") } else { &state.market.listing_new_category })
                                .show_ui(ui, |ui| {
                                    for cat in &create_cats {
                                        if ui
                                            .selectable_label(state.market.listing_new_category == *cat, cat.as_str())
                                            .hint("market.category_option_hint")
                                            .clicked()
                                        {
                                            state.market.listing_new_category = cat.clone();
                                        }
                                    }
                                })
                                .response
                                .hint("market.form_category_hint");
                        });
                        ui.add_space(theme.spacing_sm);
                        ui.horizontal(|ui| {
                            if widgets::Button::primary(t("market.publish_button"))
                                .hint("market.publish_listing_hint")
                                .show(ui, theme)
                                && !state.market.listing_new_title.trim().is_empty()
                            {
                                let fields = [&state.market.listing_new_title, &state.market.listing_new_description, &state.market.listing_new_price];
                                if crate::engine::warnings::holds_own_phrase(state, &fields.map(|s| s.as_str())) {
                                    state.market.listing_status = crate::net::warnings::guard_line().to_string(); // step F's guard
                                } else if connected {
                                    // Same contract as web: client mints the id,
                                    // the relay stores + broadcasts listing_new
                                    // (which is what adds it to our list - no
                                    // local echo, the round-trip IS the confirm).
                                    let msg = serde_json::json!({
                                        "type": "listing_create",
                                        "id": new_listing_id(),
                                        "title": state.market.listing_new_title.trim(),
                                        "description": state.market.listing_new_description.trim(),
                                        "category": if state.market.listing_new_category.is_empty() { "Other" } else { state.market.listing_new_category.as_str() },
                                        "price": state.market.listing_new_price.trim(),
                                    });
                                    if let Some(ws) = &state.chat.ws_client {
                                        ws.send(&msg.to_string());
                                    }
                                    state.market.listing_status = t("market.publishing").to_string();
                                    state.market.listing_new_title.clear();
                                    state.market.listing_new_description.clear();
                                    state.market.listing_new_price.clear();
                                    state.market.listing_new_category.clear();
                                    state.market.listing_show_new_form = false;
                                } else {
                                    state.market.listing_status =
                                        t("market.publish_needs_server").to_string();
                                }
                            }
                            ui.add_space(theme.spacing_sm);
                            if widgets::Button::secondary(t("common.cancel"))
                                .hint("market.cancel_listing_hint")
                                .show(ui, theme)
                            {
                                state.market.listing_show_new_form = false;
                            }
                        });
                    });
                    ui.add_space(theme.spacing_sm);
                }

                // Filter and sort listings
                let search_lower = state.market.listing_search.to_lowercase();
                let sort_order = with_state(|ps| ps.sort_order);
                let mut filtered: Vec<usize> = state.market.listings.iter().enumerate()
                    .filter(|(_, l)| {
                        if !search_lower.is_empty()
                            && !l.title.to_lowercase().contains(&search_lower)
                            && !l.description.to_lowercase().contains(&search_lower)
                        {
                            return false;
                        }
                        if !state.market.listing_filter_category.is_empty() && l.category != state.market.listing_filter_category {
                            return false;
                        }
                        true
                    })
                    .map(|(i, _)| i)
                    .collect();

                // Apply sort (prices are free text - sort by leading number)
                match sort_order {
                    SortOrder::PriceLowHigh => {
                        filtered.sort_by(|&a, &b| {
                            price_num(&state.market.listings[a].price)
                                .partial_cmp(&price_num(&state.market.listings[b].price))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        });
                    }
                    SortOrder::PriceHighLow => {
                        filtered.sort_by(|&a, &b| {
                            price_num(&state.market.listings[b].price)
                                .partial_cmp(&price_num(&state.market.listings[a].price))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        });
                    }
                    SortOrder::Newest => {
                        // The relay returns newest-first; broadcasts insert at
                        // the front - natural order IS newest.
                    }
                    SortOrder::Relevance => {
                        // Keep natural order
                    }
                }

                if filtered.is_empty() {
                    ui.add_space(theme.spacing_xl);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(t("market.no_listings")).size(theme.font_size_heading).color(theme.text_muted()));
                        let hint = if connected {
                            t("market.no_listings_connected")
                        } else {
                            t("market.no_listings_offline")
                        };
                        ui.label(RichText::new(hint).color(theme.text_secondary()));
                    });
                } else {
                    // Result count
                    ui.label(RichText::new(tn("market.listings_count", filtered.len() as i64, &[])).color(theme.text_muted()).size(theme.font_size_small));
                    ui.add_space(theme.spacing_xs);

                    ScrollArea::vertical().show(ui, |ui| {
                        // 3-column card grid
                        let chunks: Vec<&[usize]> = filtered.chunks(3).collect();
                        for chunk in chunks {
                            ui.horizontal(|ui| {
                                for &idx in chunk {
                                    let listing = &state.market.listings[idx];
                                    let card_width = 260.0;
                                    ui.allocate_ui(Vec2::new(card_width, 120.0), |ui| {
                                        widgets::card(ui, theme, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(&listing.title).color(theme.text_primary()));
                                                widgets::badge_sm(ui, theme, &listing.category, category_color(&listing.category));
                                            });
                                            let price = if listing.price.is_empty() { t("market.price_on_request").to_string() } else { listing.price.clone() };
                                            ui.label(RichText::new(price).size(theme.font_size_heading).color(theme.accent()));
                                            // Short description
                                            if !listing.description.is_empty() {
                                                let preview: String = listing.description.chars().take(60).collect();
                                                let suffix = if listing.description.chars().count() > 60 { "..." } else { "" };
                                                ui.label(RichText::new(format!("{}{}", preview, suffix)).color(theme.text_muted()).size(theme.font_size_small));
                                            }
                                            ui.label(RichText::new(tf("market.seller_line", &[("name", &seller_label(listing))])).color(theme.text_muted()).size(theme.font_size_small));
                                            let id = listing.id.clone();
                                            if widgets::Button::secondary(t("market.view"))
                                                .hint("market.view_hint")
                                                .show(ui, theme)
                                            {
                                                state.market.listing_selected = Some(id);
                                                with_state(|ps| ps.detail_view = true);
                                            }
                                        });
                                    });
                                }
                            });
                            ui.add_space(theme.spacing_xs);
                        }
                    });
                }
            }
        }));

    // Deferred delete (collected inside the listing borrow above): the relay
    // enforces ownership and broadcasts listing_deleted, which removes it
    // from our list - no local removal here, the round-trip is the truth.
    if let Some(id) = delete_listing_id {
        if let Some(ws) = &state.chat.ws_client {
            ws.send(&serde_json::json!({"type": "listing_delete", "id": id}).to_string());
        }
        state.market.listing_status = t("market.deleting_listing").to_string();
        close_detail = true;
    }

    if close_detail {
        with_state(|ps| ps.detail_view = false);
        state.market.listing_selected = None;
    }
}
