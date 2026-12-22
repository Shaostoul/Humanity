//! Market directory: the signed provider/offering catalog (v0.1141).
//!
//! The read side of the Market: every view here is a query over the relay's
//! `GET /api/v2/objects` (object_type=provider_v1 / offering_v1). Payloads
//! are canonical CBOR signed by the merchant's chat identity; we decode them
//! with ciborium (the native build always carries the relay feature) and
//! resolve LATEST revisions client-side: an offering's identity is
//! (provider root, offering_key), a provider's identity is its root object
//! id, newest `updated_at` wins. Settlement is directory-only by design:
//! this page lists and introduces, it never moves money.

use crate::net::http::RequestExt;
use egui::{RichText, ScrollArea};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver};

use humanity_core::i18n::{t, tf, tn};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::{with_hint, Hint};
use crate::gui::{GuiState, MarketCategory};

// ── Decoded view rows ───────────────────────────────────────────────────────

/// One provider (shop / org / neighbor), latest revision.
#[derive(Debug, Clone)]
pub struct DirProvider {
    /// Root object id: the id offerings reference (a provider UPDATE carries
    /// `provider_ref` back to this root; the first revision IS the root).
    pub root_id: String,
    /// Full Dilithium3 public key, hex: the merchant's chat identity.
    pub author_key_hex: String,
    pub display_name: String,
    pub kind: String,
    pub backed_by: String,
    pub description: String,
    pub status: String,
    pub contact_preferred: String,
    pub website: Option<String>,
    pub area_count: usize,
    pub languages: Vec<String>,
    pub updated_at: i64,
}

/// One offering (good or service), latest revision.
#[derive(Debug, Clone)]
pub struct DirOffering {
    pub provider_root: String,
    pub offering_key: String,
    pub kind: String,    // good | service
    pub reality: String, // real | sim
    pub title: String,
    pub description: String,
    pub category: String, // vocabulary id (lowercase snake_case)
    pub tags: Vec<String>,
    pub status: String,
    pub updated_at: i64,
    pub expires_at: Option<i64>,
    pub ttl_days: i64,
    pub fulfillment: Vec<String>,
    // price
    pub price_mode: String,
    pub price_amount: Option<f64>,
    pub price_amount_max: Option<f64>,
    pub price_currency: String,
    pub price_unit: String,
    pub price_accepts: Vec<String>,
    pub price_notes: String,
    // settlement (directory-only today)
    pub contact_via: String,
    pub checkout_uri: Option<String>,
    pub instructions: String,
    // good branch
    pub condition: String,
    pub availability_mode: String,
    pub quantity_available: Option<i64>,
    pub lead_time_days: Option<i64>,
    // service branch
    pub action: String,
    pub schedule_kind: String,
    pub duration_minutes: Option<i64>,
    pub location_mode: String,
}

impl DirOffering {
    /// Stable UI selection key.
    fn sel_key(&self) -> String {
        format!("{}/{}", self.provider_root, self.offering_key)
    }

    /// Hidden once past its explicit expiry, or past `ttl_days` since the
    /// last touch (default 30, the schema's freshness contract: re-importing
    /// IS the keepalive, so the directory never fills with ghosts).
    fn expired(&self, now_ms: i64) -> bool {
        if let Some(exp) = self.expires_at {
            return exp <= now_ms;
        }
        self.updated_at + self.ttl_days.clamp(1, 365) * 86_400_000 <= now_ms
    }
}

// ── CBOR field extraction (mirrors the relay validator's shapes) ────────────

type CborMap = Vec<(ciborium::Value, ciborium::Value)>;

fn as_map(v: &ciborium::Value) -> Option<&CborMap> {
    match v {
        ciborium::Value::Map(m) => Some(m),
        _ => None,
    }
}

fn get<'a>(m: &'a CborMap, key: &str) -> Option<&'a ciborium::Value> {
    m.iter()
        .find(|(k, _)| matches!(k, ciborium::Value::Text(t) if t == key))
        .map(|(_, v)| v)
}

fn field_text(m: &CborMap, key: &str) -> Option<String> {
    match get(m, key) {
        Some(ciborium::Value::Text(t)) => Some(t.clone()),
        _ => None,
    }
}

fn int(m: &CborMap, key: &str) -> Option<i64> {
    match get(m, key) {
        Some(ciborium::Value::Integer(i)) => i64::try_from(*i).ok(),
        _ => None,
    }
}

/// A decimal written as text ("24.99"), the grammar the relay's validator holds (BUG-517: canonical
/// CBOR has no floats, so an amount is text), read as the website's `dirDecimal` reads it.
fn decimal(m: &CborMap, key: &str) -> Option<f64> {
    match get(m, key) {
        Some(ciborium::Value::Text(t)) => humanity_protocol::market_payloads::decimal_text(t, true),
        _ => None,
    }
}

fn strs(m: &CborMap, key: &str) -> Vec<String> {
    match get(m, key) {
        Some(ciborium::Value::Array(a)) => a
            .iter()
            .filter_map(|v| match v {
                ciborium::Value::Text(t) => Some(t.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn tbl<'a>(m: &'a CborMap, key: &str) -> Option<&'a CborMap> {
    get(m, key).and_then(as_map)
}

fn decode_provider(object_id: &str, author_key_hex: &str, payload: &[u8]) -> Option<DirProvider> {
    // The one decoder (BUG-517): a payload not in its one form is not read, as on the website.
    let value = humanity_protocol::encoding::from_canonical_bytes(payload).ok()?;
    let m = as_map(&value)?;
    let root_id = field_text(m, "provider_ref").unwrap_or_else(|| object_id.to_string());
    let contact = tbl(m, "contact");
    Some(DirProvider {
        root_id,
        author_key_hex: author_key_hex.to_string(),
        display_name: field_text(m, "display_name")?,
        kind: field_text(m, "kind").unwrap_or_default(),
        backed_by: field_text(m, "backed_by").unwrap_or_default(),
        description: field_text(m, "description").unwrap_or_default(),
        status: field_text(m, "status").unwrap_or_default(),
        contact_preferred: contact.and_then(|c| field_text(c, "preferred")).unwrap_or_default(),
        website: contact.and_then(|c| field_text(c, "website")),
        area_count: match get(m, "service_areas") {
            Some(ciborium::Value::Array(a)) => a.len(),
            _ => 0,
        },
        languages: strs(m, "languages"),
        updated_at: int(m, "updated_at").unwrap_or(0),
    })
}

fn decode_offering(payload: &[u8]) -> Option<DirOffering> {
    // The one decoder (BUG-517): a payload not in its one form is not read, as on the website.
    let value = humanity_protocol::encoding::from_canonical_bytes(payload).ok()?;
    let m = as_map(&value)?;
    let price = tbl(m, "price");
    let settlement = tbl(m, "settlement");
    let good = tbl(m, "good");
    let service = tbl(m, "service");
    let availability = service.and_then(|s| tbl(s, "availability"));
    Some(DirOffering {
        provider_root: field_text(m, "provider_ref")?,
        offering_key: field_text(m, "offering_key")?,
        kind: field_text(m, "kind")?,
        reality: field_text(m, "reality").unwrap_or_else(|| "real".to_string()),
        title: field_text(m, "title")?,
        description: field_text(m, "description").unwrap_or_default(),
        category: field_text(m, "category").unwrap_or_default(),
        tags: strs(m, "tags"),
        status: field_text(m, "status").unwrap_or_default(),
        updated_at: int(m, "updated_at").unwrap_or(0),
        expires_at: int(m, "expires_at"),
        ttl_days: int(m, "ttl_days").unwrap_or(30),
        fulfillment: strs(m, "fulfillment"),
        price_mode: price.and_then(|p| field_text(p, "mode")).unwrap_or_default(),
        price_amount: price.and_then(|p| decimal(p, "amount")),
        price_amount_max: price.and_then(|p| decimal(p, "amount_max")),
        price_currency: price.and_then(|p| field_text(p, "currency")).unwrap_or_default(),
        price_unit: price.and_then(|p| field_text(p, "unit")).unwrap_or_default(),
        price_accepts: price.map(|p| strs(p, "accepts")).unwrap_or_default(),
        price_notes: price.and_then(|p| field_text(p, "notes")).unwrap_or_default(),
        contact_via: settlement.and_then(|s| field_text(s, "contact_via")).unwrap_or_default(),
        checkout_uri: settlement.and_then(|s| field_text(s, "checkout_uri")),
        instructions: settlement.and_then(|s| field_text(s, "instructions")).unwrap_or_default(),
        condition: good.and_then(|g| field_text(g, "condition")).unwrap_or_default(),
        availability_mode: good.and_then(|g| field_text(g, "availability_mode")).unwrap_or_default(),
        quantity_available: good.and_then(|g| int(g, "quantity_available")),
        lead_time_days: good.and_then(|g| int(g, "lead_time_days")),
        action: service.and_then(|s| field_text(s, "action")).unwrap_or_default(),
        schedule_kind: availability.and_then(|a| field_text(a, "schedule_kind")).unwrap_or_default(),
        duration_minutes: service.and_then(|s| int(s, "duration_minutes")),
        location_mode: tbl(m, "location").and_then(|l| field_text(l, "mode")).unwrap_or_default(),
    })
}

// ── Fetch + latest-revision resolution ──────────────────────────────────────

type FetchResult = Result<(Vec<DirProvider>, Vec<DirOffering>), String>;

/// One REST round per object type; decode, then keep only the newest
/// revision per identity. Runs on a worker thread (same pattern as the
/// classifieds' reviews fetch).
fn fetch_directory(base: &str) -> FetchResult {
    let rows = |object_type: &str| -> Result<Vec<serde_json::Value>, String> {
        let url = format!("{base}/api/v2/objects?object_type={object_type}&limit=500");
        let body = crate::net::http::get(&url)
            .within(std::time::Duration::from_secs(10))
            .call()
            .map_err(|e| format!("{object_type}: {e}"))?
            .into_body().read_to_string()
            .map_err(|e| format!("{object_type} read: {e}"))?;
        serde_json::from_str::<Vec<serde_json::Value>>(&body)
            .map_err(|e| format!("{object_type} parse: {e}"))
    };
    use base64::Engine as _;
    let b64 = base64::engine::general_purpose::STANDARD;

    // Providers: newest revision per root id wins.
    let mut providers: HashMap<String, DirProvider> = HashMap::new();
    for row in rows("provider_v1")? {
        let object_id = row.get("object_id").and_then(|v| v.as_str()).unwrap_or_default();
        let key_hex = row
            .get("author_public_key_b64")
            .and_then(|v| v.as_str())
            .and_then(|s| b64.decode(s).ok())
            .map(hex::encode)
            .unwrap_or_default();
        let Some(payload) = row
            .get("payload_b64")
            .and_then(|v| v.as_str())
            .and_then(|s| b64.decode(s).ok())
        else {
            continue;
        };
        if let Some(p) = decode_provider(object_id, &key_hex, &payload) {
            match providers.get(&p.root_id) {
                Some(old) if old.updated_at >= p.updated_at => {}
                _ => {
                    providers.insert(p.root_id.clone(), p);
                }
            }
        }
    }

    // Offerings: newest revision per (provider root, offering_key) wins;
    // `received_at` breaks updated_at ties (a re-import touches freshness).
    let mut offerings: HashMap<(String, String), (i64, DirOffering)> = HashMap::new();
    for row in rows("offering_v1")? {
        let received = row.get("received_at").and_then(|v| v.as_i64()).unwrap_or(0);
        let Some(payload) = row
            .get("payload_b64")
            .and_then(|v| v.as_str())
            .and_then(|s| b64.decode(s).ok())
        else {
            continue;
        };
        if let Some(o) = decode_offering(&payload) {
            let key = (o.provider_root.clone(), o.offering_key.clone());
            match offerings.get(&key) {
                Some((old_rcv, old))
                    if (old.updated_at, *old_rcv) >= (o.updated_at, received) => {}
                _ => {
                    offerings.insert(key, (received, o));
                }
            }
        }
    }

    let mut provider_list: Vec<DirProvider> = providers.into_values().collect();
    provider_list.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    let mut offering_list: Vec<DirOffering> =
        offerings.into_values().map(|(_, o)| o).collect();
    offering_list.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    Ok((provider_list, offering_list))
}

// ── Page-local state ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SubView {
    Offerings,
    Providers,
}

struct DirPageState {
    sub: SubView,
    search: String,
    /// Selected offering (detail view), keyed `provider_root/offering_key`.
    selected: Option<String>,
    /// Storefront filter: only this provider's offerings.
    provider_filter: Option<String>,
    rx: Option<Receiver<FetchResult>>,
    /// Base URL the current data was fetched from ("" = never fetched).
    fetched_for: String,
    providers: Vec<DirProvider>,
    offerings: Vec<DirOffering>,
    error: String,
    loaded: bool,
    /// Snapshot mode: seeded data, never fetch (headless determinism).
    frozen: bool,
}

impl Default for DirPageState {
    fn default() -> Self {
        Self {
            sub: SubView::Offerings,
            search: String::new(),
            selected: None,
            provider_filter: None,
            rx: None,
            fetched_for: String::new(),
            providers: Vec::new(),
            offerings: Vec::new(),
            error: String::new(),
            loaded: false,
            frozen: false,
        }
    }
}

fn with_dir<R>(f: impl FnOnce(&mut DirPageState) -> R) -> R {
    thread_local! {
        static STATE: RefCell<DirPageState> = RefCell::new(DirPageState::default());
    }
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// Snapshot seeding: fill the page with representative rows so the headless
/// renderer proves the card + detail layout without a live relay.
pub fn seed_for_snapshot() {
    let now = now_ms();
    with_dir(|ps| {
        ps.fetched_for = "snapshot".to_string();
        ps.loaded = true;
        ps.frozen = true;
        ps.providers = vec![DirProvider {
            root_id: "a".repeat(64),
            author_key_hex: "b".repeat(64),
            display_name: "Riverside Tool Library".to_string(),
            kind: "mutual_aid".to_string(),
            backed_by: "identity".to_string(),
            description: "Neighborhood tool lending and repair help.".to_string(),
            status: "active".to_string(),
            contact_preferred: "in_app_dm".to_string(),
            website: None,
            area_count: 1,
            languages: vec!["en".to_string()],
            updated_at: now,
        }];
        ps.offerings = vec![
            DirOffering {
                provider_root: "a".repeat(64),
                offering_key: "drill-01".to_string(),
                kind: "good".to_string(),
                reality: "real".to_string(),
                title: "Cordless drill (borrow)".to_string(),
                description: "Weekly checkout, bring it back charged.".to_string(),
                category: "tools".to_string(),
                tags: vec!["lending".to_string()],
                status: "active".to_string(),
                updated_at: now,
                expires_at: None,
                ttl_days: 30,
                fulfillment: vec!["pickup_at_provider".to_string()],
                price_mode: "free".to_string(),
                price_amount: None,
                price_amount_max: None,
                price_currency: String::new(),
                price_unit: String::new(),
                price_accepts: Vec::new(),
                price_notes: String::new(),
                contact_via: "in_app_dm".to_string(),
                checkout_uri: None,
                instructions: String::new(),
                condition: "used_good".to_string(),
                availability_mode: "in_stock".to_string(),
                quantity_available: Some(3),
                lead_time_days: None,
                action: String::new(),
                schedule_kind: String::new(),
                duration_minutes: None,
                location_mode: "fixed_location".to_string(),
            },
            DirOffering {
                provider_root: "a".repeat(64),
                offering_key: "repair-drop-in".to_string(),
                kind: "service".to_string(),
                reality: "real".to_string(),
                title: "Saturday repair drop-in".to_string(),
                description: "Bring the broken thing; we fix it together.".to_string(),
                category: "repair".to_string(),
                tags: Vec::new(),
                status: "active".to_string(),
                updated_at: now,
                expires_at: None,
                ttl_days: 30,
                fulfillment: vec!["at_provider_location".to_string()],
                price_mode: "donation".to_string(),
                price_amount: None,
                price_amount_max: None,
                price_currency: String::new(),
                price_unit: String::new(),
                price_accepts: Vec::new(),
                price_notes: String::new(),
                contact_via: "in_person".to_string(),
                checkout_uri: None,
                instructions: String::new(),
                condition: String::new(),
                availability_mode: String::new(),
                quantity_available: None,
                lead_time_days: None,
                action: "repair".to_string(),
                schedule_kind: "walk_in".to_string(),
                duration_minutes: None,
                location_mode: "fixed_location".to_string(),
            },
        ];
    });
}

// ── Display helpers ─────────────────────────────────────────────────────────

/// Human price line: "Free", "12.50 USD each", "10 to 20 USD", "Donation".
/// The words come from `market.directory.price_*` (the website's dirPriceLine
/// reads the same keys).
fn price_line(o: &DirOffering) -> String {
    // The unit words ("each", "per dozen"), joined to the price by
    // `price_with_unit` so a language can put them in its own order.
    let unit: Option<String> = if o.price_unit.is_empty() {
        None
    } else if o.price_unit == "each" {
        Some(t("market.directory.unit_each").to_string())
    } else {
        let u = crate::gui::names::market(&o.price_unit);
        Some(tf("market.directory.unit_per", &[("unit", &u)]))
    };
    let with_unit = |price: String| match &unit {
        Some(u) => tf("market.directory.price_with_unit", &[("price", &price), ("unit", u)]),
        None => price,
    };
    match o.price_mode.as_str() {
        "free" => t("market.directory.price_free").to_string(),
        "trade" => t("market.directory.price_trade").to_string(),
        "donation" => t("market.directory.price_donation").to_string(),
        "inquire" => t("market.directory.price_ask").to_string(),
        "pay_what_you_can" => t("market.directory.price_pwyc").to_string(),
        "sliding_scale" => match (o.price_amount, o.price_amount_max) {
            (Some(a), Some(b)) => with_unit(tf(
                "market.directory.price_sliding",
                &[("min", &format!("{a:.2}")), ("max", &format!("{b:.2}")), ("currency", &o.price_currency)],
            )),
            _ => t("market.directory.price_sliding_scale").to_string(),
        },
        "range" => match (o.price_amount, o.price_amount_max) {
            (Some(a), Some(b)) => with_unit(tf(
                "market.directory.price_range",
                &[("min", &format!("{a:.2}")), ("max", &format!("{b:.2}")), ("currency", &o.price_currency)],
            )),
            _ => t("market.directory.price_range_word").to_string(),
        },
        "fixed" => match o.price_amount {
            Some(a) => with_unit(format!("{a:.2} {}", o.price_currency)),
            None => t("market.directory.price_priced").to_string(),
        },
        other => crate::gui::names::market(other),
    }
}

/// "today", "3d ago", "2mo ago" from a millisecond timestamp.
fn age_line(updated_ms: i64, now_ms: i64) -> String {
    let days = (now_ms.saturating_sub(updated_ms)) / 86_400_000;
    match days {
        0 => t("market.directory.age_today").to_string(),
        1..=59 => tf("market.directory.age_days", &[("n", &days)]),
        _ => tf("market.directory.age_months", &[("n", &(days / 30))]),
    }
}

/// What the line above the directory counts (BUG-600, GitHub #53): the offerings of this reality
/// the list can show (active, not expired) and the providers who offer them, as (offerings,
/// providers). It counted every offering's newest revision and every provider, withdrawn and
/// expired offerings and providers with nothing on offer included, so the website said "1 offering
/// from 2 providers" over a list that said there were none.
pub(crate) fn counts(offerings: &[DirOffering], reality: &str, now: i64) -> (usize, usize) {
    let live: Vec<&DirOffering> = offerings
        .iter()
        .filter(|o| o.status == "active" && !o.expired(now) && o.reality == reality)
        .collect();
    let providers: std::collections::HashSet<&str> = live.iter().map(|o| o.provider_root.as_str()).collect();
    (live.len(), providers.len())
}

/// Under an empty list, how a person puts up what they offer (GitHub #53: it named the importer's
/// command line): Publish above when it shows (a server and a signed-in identity), else how to get it.
fn draw_publish_line(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    let can = !state.servers.server_url.trim().is_empty() && state.identity.identity_keys.is_some();
    let words = if can { t("market.directory.publish_yours") } else { t("market.directory.publish_sign_in") };
    ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Vocabulary label for a category id (falls back to the id itself).
fn cat_label<'a>(cats: &'a [MarketCategory], id: &'a str) -> &'a str {
    cats.iter().find(|c| c.id == id).map(|c| c.shown.as_str()).unwrap_or(id)
}

fn enum_label(s: &str) -> String {
    crate::gui::names::market(s)
}

// ── Draw ────────────────────────────────────────────────────────────────────

/// Central-panel body of the Market page's Directory tab. The category
/// SIDEBAR is shared with the classifieds tab; `filter_label` is the selected
/// label there ("" = All), which we map back to a vocabulary id.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let base = state.servers.server_url.trim_end_matches('/').to_string();
    let reality = if state.shell.nav_top_category == "sim" { "sim" } else { "real" };
    let filter_cat_id: Option<String> = if state.market.listing_filter_category.is_empty() {
        None
    } else {
        state
            .prefs.market_categories
            .iter()
            .find(|c| c.label == state.market.listing_filter_category)
            .map(|c| c.id.clone())
    };

    // Fetch lifecycle: first view per server fetches; Refresh refetches.
    let mut want_fetch = false;
    with_dir(|ps| {
        if let Some(rx) = &ps.rx {
            match rx.try_recv() {
                Ok(Ok((providers, offerings))) => {
                    ps.providers = providers;
                    ps.offerings = offerings;
                    ps.error.clear();
                    ps.loaded = true;
                    ps.rx = None;
                }
                Ok(Err(e)) => {
                    ps.error = e;
                    ps.loaded = true;
                    ps.rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => ps.rx = None,
            }
        }
        if !base.is_empty() && ps.fetched_for != base && ps.rx.is_none() && !ps.frozen {
            want_fetch = true;
        }
    });
    let spawn_fetch = |ps: &mut DirPageState| {
        let (tx, rx) = channel();
        ps.rx = Some(rx);
        ps.fetched_for = base.clone();
        let b = base.clone();
        std::thread::spawn(move || {
            let _ = tx.send(fetch_directory(&b));
        });
    };
    if want_fetch {
        with_dir(|ps| spawn_fetch(ps));
    }

    // A successful in-app publish invalidates the fetched data: refetch so
    // the new shop/offering appears (and my_provider resolves) immediately.
    if super::market_publish::take_published() {
        with_dir(|ps| {
            if ps.rx.is_none() && !ps.frozen {
                spawn_fetch(ps);
            }
        });
    }

    // Publish view swallows the whole panel (form over browse, like detail).
    if super::market_publish::is_open() {
        let my_provider = with_dir(|ps| {
            ps.providers
                .iter()
                .find(|p| p.author_key_hex == state.profile.profile_public_key)
                .cloned()
        });
        super::market_publish::draw(ui, theme, state, &base, my_provider.as_ref());
        return;
    }

    // Detail view swallows the whole panel.
    let selected = with_dir(|ps| ps.selected.clone());
    if let Some(sel) = selected {
        let offering = with_dir(|ps| {
            ps.offerings.iter().find(|o| o.sel_key() == sel).cloned()
        });
        if let Some(o) = offering {
            let provider = with_dir(|ps| {
                ps.providers.iter().find(|p| p.root_id == o.provider_root).cloned()
            });
            draw_detail(ui, theme, state, &o, provider.as_ref());
        } else {
            with_dir(|ps| ps.selected = None);
        }
        return;
    }

    // Header row.
    let (sub, n_off, n_prov, loading) = with_dir(|ps| {
        let (n_off, n_prov) = counts(&ps.offerings, reality, now_ms());
        (ps.sub, n_off, n_prov, ps.rx.is_some())
    });
    let title = RichText::new(t("market.directory.title")).size(theme.font_size_title).color(theme.text_primary());
    // The header's buttons, drawn in whichever order the row's layout runs.
    let header_buttons = |ui: &mut egui::Ui| {
        // Publishing needs a connected server + a signed-in identity.
        if !base.is_empty()
            && state.identity.identity_keys.is_some()
            && widgets::Button::primary(t("market.directory.publish_button"))
                .hint("market.directory.publish_hint")
                .show(ui, theme)
        {
            let mine = with_dir(|ps| {
                ps.providers
                    .iter()
                    .find(|p| p.author_key_hex == state.profile.profile_public_key)
                    .cloned()
            });
            super::market_publish::open(mine.as_ref());
        }
        if !base.is_empty()
            && widgets::Button::secondary(t("common.refresh"))
                .hint("market.directory.refresh_hint")
                .show(ui, theme)
        {
            with_dir(|ps| {
                if ps.rx.is_none() {
                    spawn_fetch(ps);
                }
            });
        }
        if loading {
            ui.label(RichText::new(t("common.loading")).color(theme.text_muted()));
        }
    };
    // A phone's width beside the page's categories holds neither the title nor the title and its
    // buttons on one line, and a row drawn past the screen widens everything under it too (egui
    // grows the panel's width to the widest row), so the offering cards ran off the screen with it
    // (the phone sweep, BUG-526). There the title wraps on its own line and the buttons follow on
    // theirs; a desktop keeps the one row, the buttons at its right.
    if humanity_core::platform::device::phone() {
        ui.label(title);
        ui.horizontal_wrapped(header_buttons);
    } else {
        ui.horizontal(|ui| {
            ui.label(title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), header_buttons);
        });
    }

    // Sub-view toggle + storefront filter breadcrumb.
    ui.horizontal(|ui| {
        for (v, label, hint) in [
            (SubView::Offerings, t("market.directory.offerings"), "market.directory.offerings_tab_hint"),
            (SubView::Providers, t("market.directory.providers"), "market.directory.providers_tab_hint"),
        ] {
            if ui.selectable_label(sub == v, label).hint(hint).clicked() {
                with_dir(|ps| ps.sub = v);
            }
        }
        let filter_name = with_dir(|ps| {
            ps.provider_filter.as_ref().and_then(|root| {
                ps.providers.iter().find(|p| &p.root_id == root).map(|p| p.display_name.clone())
            })
        });
        if let Some(name) = filter_name {
            ui.separator();
            ui.label(
                RichText::new(tf("market.directory.storefront", &[("name", &name)])).color(theme.accent()),
            );
            if widgets::Button::secondary(t("market.directory.all_providers"))
                .hint("market.directory.all_providers_hint")
                .show(ui, theme)
            {
                with_dir(|ps| ps.provider_filter = None);
            }
        }
    });
    // With nothing on offer the list below says so, so no count is drawn over it (GitHub #53).
    if n_off > 0 {
        let offerings = tn("market.directory.offerings_count", n_off as i64, &[]);
        let providers = tn("market.directory.providers_count", n_prov as i64, &[]);
        ui.label(
            RichText::new(tf(
                "market.directory.summary",
                &[("offerings", &offerings), ("providers", &providers)],
            ))
            .size(theme.font_size_small)
            .color(theme.text_muted()),
        );
    }
    let err = with_dir(|ps| ps.error.clone());
    if !err.is_empty() {
        ui.label(
            RichText::new(tf("market.directory.fetch_failed", &[("error", &err)]))
                .size(theme.font_size_small)
                .color(theme.warning()),
        );
    }
    if base.is_empty() {
        ui.add_space(theme.spacing_md);
        ui.label(
            RichText::new(t("market.directory.needs_server"))
                .color(theme.warning()),
        );
        return;
    }
    ui.add_space(theme.spacing_sm);

    match sub {
        SubView::Offerings => draw_offerings(ui, theme, state, reality, filter_cat_id.as_deref()),
        SubView::Providers => draw_providers(ui, theme, state),
    }
}

fn draw_offerings(
    ui: &mut egui::Ui,
    theme: &Theme,
    state: &GuiState,
    reality: &str,
    filter_cat_id: Option<&str>,
) {
    let mut search = with_dir(|ps| ps.search.clone());
    if with_hint(ui, "market.directory.search_hint", |ui| widgets::search_bar(ui, theme, &mut search, t("market.directory.search"))) {
        // edited; stored below either way
    }
    with_dir(|ps| ps.search = search.clone());
    let needle = search.trim().to_ascii_lowercase();
    ui.add_space(theme.spacing_sm);

    let now = now_ms();
    let rows: Vec<DirOffering> = with_dir(|ps| {
        ps.offerings
            .iter()
            .filter(|o| o.status == "active" && !o.expired(now))
            .filter(|o| o.reality == reality)
            .filter(|o| filter_cat_id.map_or(true, |c| o.category == c))
            .filter(|o| {
                ps.provider_filter.as_ref().map_or(true, |root| &o.provider_root == root)
            })
            .filter(|o| {
                needle.is_empty()
                    || o.title.to_ascii_lowercase().contains(&needle)
                    || o.description.to_ascii_lowercase().contains(&needle)
                    || o.tags.iter().any(|t| t.contains(&needle))
            })
            .cloned()
            .collect()
    });

    if rows.is_empty() {
        let loaded = with_dir(|ps| ps.loaded);
        if loaded {
            // Nothing on offer at all, or nothing that matches the search or category (GitHub #53).
            let any = with_dir(|ps| counts(&ps.offerings, reality, now).0 > 0);
            let empty = if any {
                t("market.directory.none_match")
            } else if reality == "sim" {
                t("market.directory.no_sim_offerings")
            } else {
                t("market.directory.none_yet")
            };
            ui.label(RichText::new(empty).color(theme.text_muted()));
            if !any {
                draw_publish_line(ui, theme, state);
            }
        }
        return;
    }

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        for o in &rows {
            let provider_name = with_dir(|ps| {
                ps.providers
                    .iter()
                    .find(|p| p.root_id == o.provider_root)
                    .map(|p| p.display_name.clone())
                    .unwrap_or_else(|| t("market.directory.unknown_provider").to_string())
            });
            // A phone's width holds neither row on one line beside the page's categories, so there
            // each row wraps and its figure (the price, the age) follows the words instead of
            // standing at the right edge. Seen in the phone sweep (BUG-526) once the directory was
            // given rows: "Cordless drill (borrow)", "by Riverside Tool Library", "Free" and
            // "today" ran 20 to 27 points past the screen.
            let phone = humanity_core::platform::device::phone();
            let resp = widgets::card_clickable(ui, theme, |ui| {
                let title = RichText::new(&o.title).size(theme.font_size_body).color(theme.text_primary()).strong();
                let price = RichText::new(price_line(o)).size(theme.font_size_body).color(theme.accent());
                if phone {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(title);
                        ui.label(price);
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.label(title);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(price);
                        });
                    });
                }
                let age = RichText::new(age_line(o.updated_at, now)).size(theme.font_size_small).color(theme.text_muted());
                let meta = |ui: &mut egui::Ui| {
                    widgets::badge_sm(
                        ui,
                        theme,
                        cat_label(&state.prefs.market_categories, &o.category),
                        super::market::category_color(&o.category),
                    );
                    let kind_note = if o.kind == "service" {
                        tf("market.directory.service_kind", &[("action", &enum_label(&o.action))])
                    } else {
                        enum_label(&o.condition)
                    };
                    ui.label(
                        RichText::new(kind_note)
                            .size(theme.font_size_small)
                            .color(theme.text_secondary()),
                    );
                    ui.label(
                        RichText::new(tf("market.by_name", &[("name", &provider_name)]))
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                };
                if phone {
                    ui.horizontal_wrapped(|ui| {
                        meta(ui);
                        ui.label(age);
                    });
                } else {
                    ui.horizontal(|ui| {
                        meta(ui);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(age);
                        });
                    });
                }
                if !o.description.is_empty() {
                    ui.label(
                        RichText::new(&o.description)
                            .size(theme.font_size_small)
                            .color(theme.text_secondary()),
                    );
                }
            })
            .hint("market.directory.offering_card_hint");
            if resp.clicked() {
                with_dir(|ps| ps.selected = Some(o.sel_key()));
            }
            ui.add_space(theme.spacing_xs);
        }
    });
}

fn draw_providers(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    let now = now_ms();
    let rows: Vec<(DirProvider, usize)> = with_dir(|ps| {
        ps.providers
            .iter()
            .filter(|p| p.status == "active")
            .map(|p| {
                let n = ps
                    .offerings
                    .iter()
                    .filter(|o| {
                        o.provider_root == p.root_id && o.status == "active" && !o.expired(now)
                    })
                    .count();
                (p.clone(), n)
            })
            .collect()
    });
    if rows.is_empty() {
        let loaded = with_dir(|ps| ps.loaded);
        if loaded {
            ui.label(
                RichText::new(t("market.directory.no_providers_yet"))
                    .color(theme.text_muted()),
            );
            draw_publish_line(ui, theme, state);
        }
        return;
    }
    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        for (p, n_offerings) in &rows {
            let resp = widgets::card_clickable(ui, theme, |ui| {
                ui.horizontal(|ui| {
                    crate::gui::widgets::emoji::label(ui,
                        RichText::new(&p.display_name)
                            .size(theme.font_size_body)
                            .color(theme.text_primary())
                            .strong(),
                    );
                    ui.label(
                        RichText::new(enum_label(&p.kind))
                            .size(theme.font_size_small)
                            .color(theme.text_secondary()),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(tn("market.directory.offerings_count", *n_offerings as i64, &[]))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                    });
                });
                if !p.description.is_empty() {
                    ui.label(
                        RichText::new(&p.description)
                            .size(theme.font_size_small)
                            .color(theme.text_secondary()),
                    );
                }
            })
            .hint("market.directory.provider_card_hint");
            if resp.clicked() {
                with_dir(|ps| {
                    ps.provider_filter = Some(p.root_id.clone());
                    ps.sub = SubView::Offerings;
                });
            }
            ui.add_space(theme.spacing_xs);
        }
    });
}

fn draw_detail(
    ui: &mut egui::Ui,
    theme: &Theme,
    state: &GuiState,
    o: &DirOffering,
    provider: Option<&DirProvider>,
) {
    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        if widgets::Button::secondary(t("market.directory.back"))
            .hint("market.directory.back_hint")
            .show(ui, theme)
        {
            with_dir(|ps| ps.selected = None);
        }
        ui.add_space(theme.spacing_sm);
        ui.label(
            RichText::new(&o.title).size(theme.font_size_title).color(theme.accent()),
        );
        ui.horizontal(|ui| {
            widgets::badge(
                ui,
                theme,
                cat_label(&state.prefs.market_categories, &o.category),
                super::market::category_color(&o.category),
            );
            if o.reality == "sim" {
                widgets::badge_sm(ui, theme, t("market.directory.sim_badge"), theme.text_muted());
            }
        });
        ui.add_space(theme.spacing_sm);
        ui.label(
            RichText::new(price_line(o)).size(theme.font_size_title).color(theme.accent()),
        );
        if !o.price_accepts.is_empty() {
            ui.label(
                RichText::new(tf("market.directory.accepts", &[("list", &o.price_accepts.join(t("common.list_separator")))]))
                    .size(theme.font_size_small)
                    .color(theme.text_secondary()),
            );
        }
        if !o.price_notes.is_empty() {
            ui.label(
                RichText::new(&o.price_notes)
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
        }
        ui.add_space(theme.spacing_sm);
        if !o.description.is_empty() {
            widgets::card(ui, theme, |ui| {
                ui.label(RichText::new(&o.description).color(theme.text_primary()));
            });
            ui.add_space(theme.spacing_sm);
        }

        widgets::card_with_header(ui, theme, t("market.directory.details"), |ui| {
            let mut fact = |label: &str, value: String| {
                if !value.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(label).color(theme.text_muted()));
                        ui.label(RichText::new(value).color(theme.text_primary()));
                    });
                }
            };
            if o.kind == "good" {
                fact(t("market.condition_label"), enum_label(&o.condition));
                let avail = match (o.availability_mode.as_str(), o.quantity_available) {
                    ("in_stock", Some(q)) => tf("market.directory.in_stock", &[("n", &q)]),
                    ("one_off", _) => t("market.directory.one_off").to_string(),
                    ("made_to_order", _) => match o.lead_time_days {
                        Some(d) => tf("market.directory.made_to_order_lead", &[("n", &d)]),
                        None => t("market.directory.made_to_order").to_string(),
                    },
                    (a, _) => enum_label(a),
                };
                fact(t("market.directory.fact_availability"), avail);
            } else {
                fact(t("market.directory.fact_service"), enum_label(&o.action));
                fact(t("market.directory.fact_schedule"), enum_label(&o.schedule_kind));
                if let Some(d) = o.duration_minutes {
                    fact(t("market.directory.fact_duration"), tf("market.directory.duration_min", &[("n", &d)]));
                }
            }
            fact(
                t("market.directory.fact_fulfillment"),
                o.fulfillment.iter().map(|f| enum_label(f)).collect::<Vec<_>>().join(t("common.list_separator")),
            );
            fact(t("market.location_label"), enum_label(&o.location_mode));
            if !o.tags.is_empty() {
                fact(t("market.directory.fact_tags"), o.tags.join(t("common.list_separator")));
            }
            fact(t("market.directory.fact_updated"), age_line(o.updated_at, now_ms()));
        });
        ui.add_space(theme.spacing_sm);

        widgets::card_with_header(ui, theme, t("market.directory.provider"), |ui| {
            match provider {
                Some(p) => {
                    ui.horizontal(|ui| {
                        crate::gui::widgets::emoji::label(ui,
                            RichText::new(&p.display_name)
                                .color(theme.text_primary())
                                .strong(),
                        );
                        ui.label(
                            RichText::new(enum_label(&p.kind))
                                .size(theme.font_size_small)
                                .color(theme.text_secondary()),
                        );
                    });
                    if !p.description.is_empty() {
                        ui.label(
                            RichText::new(&p.description)
                                .size(theme.font_size_small)
                                .color(theme.text_secondary()),
                        );
                    }
                    ui.add_space(theme.spacing_xs);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                t("market.directory.fact_contact"),
                                enum_label(&o.contact_via)
                            ))
                            .color(theme.text_primary()),
                        );
                        if !p.author_key_hex.is_empty()
                            && widgets::Button::secondary(t("market.directory.copy_key"))
                                .hint("market.directory.copy_key_hint")
                                .show(ui, theme)
                        {
                            ui.ctx().copy_text(p.author_key_hex.clone());
                        }
                    });
                    ui.label(
                        RichText::new(t("market.directory.key_note"))
                            .size(theme.font_size_small)
                            .color(theme.text_muted()),
                    );
                    if let Some(w) = &p.website {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(t("market.directory.fact_website")).color(theme.text_muted()));
                            ui.label(RichText::new(w).color(theme.text_primary()));
                            if widgets::Button::secondary(t("market.directory.copy"))
                                .hint("market.directory.copy_website_hint")
                                .show(ui, theme)
                            {
                                ui.ctx().copy_text(w.clone());
                            }
                        });
                    }
                }
                None => {
                    ui.label(
                        RichText::new(t("market.directory.provider_missing"))
                            .color(theme.warning()),
                    );
                }
            }
            if let Some(uri) = &o.checkout_uri {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("market.directory.fact_checkout")).color(theme.text_muted()));
                    ui.label(RichText::new(uri).color(theme.text_primary()));
                    if widgets::Button::secondary(t("market.directory.copy"))
                        .hint("market.directory.copy_checkout_hint")
                        .show(ui, theme)
                    {
                        ui.ctx().copy_text(uri.clone());
                    }
                });
            }
            if !o.instructions.is_empty() {
                ui.label(
                    RichText::new(&o.instructions)
                        .size(theme.font_size_small)
                        .color(theme.text_secondary()),
                );
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line above the directory counts what its list can show (BUG-600, GitHub #53): two
    /// offerings on offer from one provider, beside a withdrawn one, an expired one and one of the
    /// other reality, each from a provider of its own. The line as it was counted every row and
    /// every provider (`offerings.len()`, `providers.len()`): 5 offerings here, over a list of 2.
    #[test]
    fn the_line_counts_only_what_the_list_can_show() {
        seed_for_snapshot();
        let now = now_ms();
        let on_offer = with_dir(|ps| ps.offerings[0].clone());
        let mut also = on_offer.clone();
        also.offering_key = "also".to_string();
        let mut gone = on_offer.clone();
        gone.offering_key = "gone".to_string();
        gone.provider_root = "d".repeat(64);
        gone.status = "withdrawn".to_string();
        let mut old = on_offer.clone();
        old.offering_key = "old".to_string();
        old.provider_root = "e".repeat(64);
        old.expires_at = Some(now - 1);
        let mut sim = on_offer.clone();
        sim.offering_key = "sim".to_string();
        sim.provider_root = "f".repeat(64);
        sim.reality = "sim".to_string();
        let rows = vec![on_offer, also, gone, old, sim];
        assert_eq!(counts(&rows, "real", now), (2, 1), "the two on offer, from the one provider offering them");
        assert_eq!(counts(&rows, "sim", now), (1, 1), "the other reality counts its own");
        assert_eq!(counts(&[], "real", now), (0, 0), "nothing on offer counts nothing (and no line is drawn)");
    }

    /// A payload as every app writes it: the canonical encoding (BUG-517).
    fn cbor_bytes(v: ciborium::Value) -> Vec<u8> {
        humanity_protocol::encoding::to_canonical_bytes(&v).unwrap()
    }

    fn t(s: &str) -> ciborium::Value {
        ciborium::Value::Text(s.to_string())
    }
    fn kv(k: &str, v: ciborium::Value) -> (ciborium::Value, ciborium::Value) {
        (t(k), v)
    }

    /// A canonical offering decodes, its amount decimal text (BUG-517). Red first, 2026-12-13, with the
    /// directory as it was at feb0a73f5: the price showed "Priced", not "4.50 USD per dozen" (a text
    /// amount was not read), so the run stopped before the repeated-key line below it.
    #[test]
    fn decodes_a_minimal_offering_payload() {
        let payload = cbor_bytes(ciborium::Value::Map(vec![
            kv("provider_ref", t(&"c".repeat(64))),
            kv("offering_key", t("eggs-dozen")),
            kv("kind", t("good")),
            kv("reality", t("real")),
            kv("title", t("Fresh eggs")),
            kv("category", t("food")),
            kv("status", t("active")),
            kv("updated_at", ciborium::Value::Integer(1_700_000_000_000i64.into())),
            kv("fulfillment", ciborium::Value::Array(vec![t("pickup_at_provider")])),
            kv(
                "price",
                ciborium::Value::Map(vec![
                    kv("mode", t("fixed")),
                    kv("amount", t("4.50")),
                    kv("currency", t("USD")),
                    kv("unit", t("dozen")),
                ]),
            ),
            kv(
                "settlement",
                ciborium::Value::Map(vec![
                    kv("mode", t("directory")),
                    kv("contact_via", t("in_app_dm")),
                ]),
            ),
            kv(
                "good",
                ciborium::Value::Map(vec![
                    kv("condition", t("new")),
                    kv("availability_mode", t("in_stock")),
                    kv("quantity_available", ciborium::Value::Integer(12i64.into())),
                ]),
            ),
        ]));
        let o = decode_offering(&payload).expect("decodes");
        assert_eq!(o.title, "Fresh eggs");
        assert_eq!(o.category, "food");
        assert_eq!(o.price_mode, "fixed");
        assert_eq!(o.quantity_available, Some(12));
        assert_eq!(price_line(&o), "4.50 USD per dozen");
        assert!(!o.expired(1_700_000_000_001));
        // TTL default 30 days: expired 31 days later.
        assert!(o.expired(1_700_000_000_000 + 31 * 86_400_000));
        // BUG-517: read through the one decoder, so the same offering with a repeated key is not read
        // at all (the plain read took the first of two titles; the website, the last).
        assert!(payload[0] > 0xa0 && payload[0] < 0xb7, "a map of fewer than 23 pairs");
        let mut whole = vec![payload[0] + 1];
        whole.extend_from_slice(&payload[1..]);
        whole.extend(cbor_bytes(t("title")));
        whole.extend(cbor_bytes(t("Rotten eggs")));
        assert!(decode_offering(&whole).is_none(), "a repeated key: not read");
    }

    #[test]
    fn provider_root_follows_provider_ref_on_updates() {
        let root = "d".repeat(64);
        let update = cbor_bytes(ciborium::Value::Map(vec![
            kv("provider_ref", t(&root)),
            kv("display_name", t("Riverside Tool Library")),
            kv("kind", t("mutual_aid")),
            kv("backed_by", t("identity")),
            kv("description", t("tools")),
            kv("status", t("active")),
            kv("updated_at", ciborium::Value::Integer(2i64.into())),
        ]));
        let p = decode_provider("ff00", "aabb", &update).expect("decodes");
        assert_eq!(p.root_id, root, "updates keep the root identity");
        let first = cbor_bytes(ciborium::Value::Map(vec![
            kv("display_name", t("Riverside Tool Library")),
            kv("kind", t("mutual_aid")),
            kv("backed_by", t("identity")),
            kv("description", t("tools")),
            kv("status", t("active")),
            kv("updated_at", ciborium::Value::Integer(1i64.into())),
        ]));
        let p0 = decode_provider("ff00", "aabb", &first).expect("decodes");
        assert_eq!(p0.root_id, "ff00", "first revision is its own root");
    }
}
