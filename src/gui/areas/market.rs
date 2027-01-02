//! Market, listings and wallet: one area of `GuiState`, the base service's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.market.<field>`. The area's fields, as the design's sort names them: Market, listings, wallet.

#[allow(unused_imports)]
use crate::gui::*;

pub struct MarketArea {
    pub listings: Vec<GuiListing>,
    /// Set once listing_browse has been sent this connection; cleared on
    /// disconnect so a reconnect re-syncs. (v0.752)
    pub listings_synced: bool,
    /// One-line market feedback ("Listing published", errors).
    pub listing_status: String,
    pub listing_search: String,
    pub listing_filter_category: String,
    /// Real makers' goods (pages/real_products.rs), from `data/products/`.
    pub shelf: crate::gui::pages::real_products::Shelf,
    /// Detail-view selection by LISTING ID (not index: live broadcasts
    /// reorder the vector under the open detail view).
    pub listing_selected: Option<String>,
    /// Reviews for the OPEN detail listing (v0.755), fetched over REST.
    pub listing_reviews: Vec<GuiReview>,
    /// Which listing the loaded reviews belong to ("" = none loaded).
    pub listing_reviews_for: String,
    /// In-flight REST fetch of the reviews list.
    pub listing_reviews_rx:
        Option<std::sync::mpsc::Receiver<Result<(Vec<GuiReview>, f32, i64), String>>>,
    pub listing_reviews_avg: f32,
    pub listing_reviews_count: i64,
    /// Review form drafts (detail view).
    pub review_rating_draft: i32,
    pub review_comment_draft: String,
    pub listing_show_new_form: bool,
    pub listing_new_title: String,
    pub listing_new_description: String,
    pub listing_new_price: String,
    pub listing_new_category: String,
    pub wallet_balance: f64,
    pub wallet_address: String,
    pub wallet_network: WalletNetwork,
    pub wallet_transactions: Vec<WalletTransaction>,
    pub wallet_sol_price: f64,
    /// The Wallet page's coin checker (pages/coin_check.rs, 2026-12-22).
    pub coin_check: crate::gui::pages::coin_check::CoinCheck,
}

impl Default for MarketArea {
    fn default() -> Self {
        Self {
            listings: Vec::new(),
            listings_synced: false,
            listing_status: String::new(),
            listing_search: String::new(),
            listing_filter_category: String::new(),
            shelf: Default::default(),
            listing_selected: None,
            listing_reviews: Vec::new(),
            listing_reviews_for: String::new(),
            listing_reviews_rx: None,
            listing_reviews_avg: 0.0,
            listing_reviews_count: 0,
            review_rating_draft: 5,
            review_comment_draft: String::new(),
            listing_show_new_form: false,
            listing_new_title: String::new(),
            listing_new_description: String::new(),
            listing_new_price: String::new(),
            listing_new_category: String::new(),
            wallet_balance: 0.0,
            wallet_address: String::new(),
            wallet_network: WalletNetwork::Devnet,
            wallet_transactions: Vec::new(),
            wallet_sol_price: 0.0,
            coin_check: Default::default(),
        }
    }
}
