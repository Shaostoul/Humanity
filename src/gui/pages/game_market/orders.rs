//! PLAY'S MARKET: SELL ORDERS (2026-12-20, docs/design/top-menu-and-game-pages.md section 10, the
//! fourth of Play's pages). The desktop's twin of the website's order book (web/pages/market-trades.js,
//! "Sell orders"), over the relay's `/api/trade/*` (src/relay/api_market.rs): a sell order is a kind of
//! game item at a price per unit; anyone finds the open ones for an item type, buys some (the server
//! records the sale), and the seller takes theirs down.
//!
//! THE SERVER KEEPS ONLY THE RECORD (storage/trading.rs `fill_trade_order`): no items and no money
//! move when an order is bought from, so Buy's words say so and what to do next (a trade with the
//! seller, which moves items when both confirm in the desktop game), never just "Bought".
//!
//! EVERY WRITE IS SIGNED the way the relay checks it (`signed_request::check`): Dilithium over
//! `hum/request/v2\n{audience}\n{purpose}\n{timestamp}` (`IdentityKeys::sign_request`), with the purpose
//! the relay builds from the request, so a signature is good for exactly one order: [`order_purpose`],
//! [`cancel_purpose`], [`fill_purpose`]. A cancel's signed fields ride in its body, never the address
//! (BUG-518: in the address they make about 10 KB, which nginx refuses).
//!
//! Nothing here runs on the frame: a request is a [`Job`] sent to a worker thread, its [`Answer`] read
//! back on a later frame. What the page holds (the search, the rows, the form) is page-local state,
//! kept while the app runs, like the trades' own (market_trades.rs `with_state`).

use std::cell::RefCell;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

use egui::{RichText, Ui};
use humanity_core::i18n::{t, t_marked, tf};
use serde_json::{json, Value};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;
use crate::net::http::RequestExt;

/// One open sell order, as the server lists it (src/relay/storage/trading.rs `TradeOrder`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Order {
    pub id: i64,
    pub seller_key: String,
    pub item_type: String,
    pub item_id: String,
    pub quantity: i64,
    pub remaining: i64,
    pub price: f64,
    pub currency: String,
}

/// One sale from a sell order, as the server's history lists it (`TradeHistoryRecord`), seen from
/// this person's side.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sale {
    pub item_type: String,
    pub quantity: i64,
    pub price: f64,
    pub total: f64,
    /// When, in milliseconds since 1970.
    pub at_ms: i64,
    /// True when this person bought; false when they sold.
    pub bought: bool,
}

/// The open orders and the last trade price from `GET /api/trade/orders` (unreadable rows left out).
pub fn parse_orders(v: &Value) -> (Vec<Order>, Option<f64>) {
    let rows = v.get("orders").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    let orders = rows
        .iter()
        .filter_map(|o| {
            Some(Order {
                id: o.get("id")?.as_i64()?,
                seller_key: o.get("seller_key")?.as_str()?.to_string(),
                item_type: o.get("item_type")?.as_str()?.to_string(),
                item_id: o.get("item_id").and_then(Value::as_str).unwrap_or("").to_string(),
                quantity: o.get("quantity")?.as_i64()?,
                remaining: o.get("remaining_qty")?.as_i64()?,
                price: o.get("price_per_unit")?.as_f64()?,
                currency: o.get("currency").and_then(Value::as_str).unwrap_or("").to_string(),
            })
        })
        .collect();
    (orders, v.get("market_price").and_then(Value::as_f64))
}

/// The sales from `GET /api/trade/history`, each as bought or sold by `me`.
pub fn parse_history(v: &Value, me: &str) -> Vec<Sale> {
    v.as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[])
        .iter()
        .filter_map(|h| {
            Some(Sale {
                item_type: h.get("item_type")?.as_str()?.to_string(),
                quantity: h.get("quantity")?.as_i64()?,
                price: h.get("price_per_unit")?.as_f64()?,
                total: h.get("total_price")?.as_f64()?,
                at_ms: h.get("timestamp").and_then(Value::as_i64).unwrap_or(0),
                bought: h.get("buyer_key").and_then(Value::as_str) == Some(me),
            })
        })
        .collect()
}

/// The purpose a new order is signed over: the relay's `trade_order_purpose`, every field the order
/// carries (the item, its id, none here as on the website, the quantity, the price, the currency).
pub fn order_purpose(item_type: &str, quantity: i64, price: f64, currency: &str) -> String {
    format!("trade_order\n{item_type}\n\n{quantity}\n{price}\n{currency}")
}

/// The purpose a cancel is signed over (the relay's `cancel_trade_order`).
pub fn cancel_purpose(id: i64) -> String {
    format!("cancel_order\n{id}")
}

/// The purpose a purchase is signed over (the relay's `fill_trade_order`).
pub fn fill_purpose(id: i64, quantity: i64) -> String {
    format!("fill_order\n{id}\n{quantity}")
}

/// One currency an order can ask for: what the order carries, and the key of its words (none for a
/// name shown as it is, such as SOL).
#[derive(Clone, Debug, PartialEq)]
struct Currency {
    id: String,
    label: Option<String>,
}

impl Currency {
    fn words(&self) -> String {
        match &self.label {
            Some(key) => humanity_core::i18n::t_dyn(key).to_string(),
            None => self.id.clone(),
        }
    }
}

/// The currencies in a currencies file's text (data/market/order_currencies.json), or none when it
/// does not read.
fn parse_currencies(text: &str) -> Vec<Currency> {
    let Ok(v) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    v.get("currencies").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
        .iter()
        .filter_map(|c| Some(Currency { id: c.get("id")?.as_str()?.to_string(), label: c.get("label").and_then(Value::as_str).map(str::to_string) }))
        .collect()
}

/// The currencies an order can ask for, the website's too, from data/market/order_currencies.json,
/// read when the form is drawn (moddable, picked up at once); a missing or unreadable file leaves
/// credits.
fn currencies() -> Vec<Currency> {
    let path = humanity_core::storage::data_dir().join("market").join("order_currencies.json");
    let list = std::fs::read_to_string(&path).map(|s| parse_currencies(&s)).unwrap_or_default();
    if list.is_empty() {
        vec![Currency { id: "credits".into(), label: Some("market.orders.credits".into()) }]
    } else {
        list
    }
}

/// A request for the worker thread.
#[derive(Clone, Debug)]
enum Job {
    Orders(String),
    Create { item_type: String, quantity: i64, price: f64, currency: String },
    Cancel(i64),
    Fill(i64, i64),
    History,
}

/// What came back.
enum Answer {
    Orders { item: String, orders: Vec<Order>, price: Option<f64> },
    /// A write went through: the words to show, and the item type to look at again.
    Done { words: String, again: Option<String> },
    History(Vec<Sale>),
    Failed(String),
}

/// The page's own state: the search, what the server last said, the form.
#[derive(Default)]
struct OrdersState {
    search: String,
    shown_item: Option<String>,
    orders: Vec<Order>,
    market_price: Option<f64>,
    history: Vec<Sale>,
    history_asked: bool,
    status: String,
    form_item: String,
    form_qty: String,
    form_price: String,
    form_currency: String,
    /// How many to buy, typed beside each order, by its id.
    buy_qty: Vec<(i64, String)>,
    /// An order whose Cancel was pressed once: the second press takes it down.
    confirm_cancel: Option<i64>,
    /// The requests still out, each with its own answer, so one never takes the place of another
    /// (a search while the history is on its way).
    pending: Vec<Receiver<Answer>>,
}

fn with_state<R>(f: impl FnOnce(&mut OrdersState) -> R) -> R {
    thread_local! {
        static STATE: RefCell<OrdersState> = RefCell::new(OrdersState { form_qty: "1".into(), form_price: "1".into(), ..Default::default() });
    }
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// What a signed request needs: the server's address, the person's key and their keys to sign with.
struct Signer {
    base: String,
    key: String,
    keys: crate::net::keys::IdentityKeys,
}

fn signer(state: &GuiState) -> Option<Signer> {
    let keys = state.identity.identity_keys.as_ref()?.clone();
    if state.profile.profile_public_key.is_empty() {
        return None;
    }
    let base = crate::gui::pages::files::base_of(state);
    if base.is_empty() {
        return None;
    }
    Some(Signer { base, key: state.profile.profile_public_key.clone(), keys })
}

/// Run `job` on a worker thread; its answer is read on a later frame.
fn start(state: &GuiState, job: Job) {
    let base = crate::gui::pages::files::base_of(state);
    let me = state.profile.profile_public_key.clone();
    let signer = signer(state);
    let (tx, rx) = channel();
    with_state(|s| {
        s.pending.push(rx);
        s.status.clear();
    });
    std::thread::spawn(move || {
        let _ = tx.send(run(&base, &me, signer.as_ref(), job));
    });
}

/// One request, blocking (on the worker thread). The reads need nobody signed in; the writes do.
fn run(base: &str, me: &str, signer: Option<&Signer>, job: Job) -> Answer {
    let base = base.trim_end_matches('/');
    let ts = crate::net::identity::next_request_timestamp();
    let not_signed_in = || Answer::Failed(t("market.orders.not_signed_in_app").to_string());
    match job {
        Job::Orders(item) => orders(base, item),
        Job::History => match get(&format!("{base}/api/trade/history?key={}&limit=20", encode(me))) {
            Ok(v) => Answer::History(parse_history(&v, me)),
            Err(why) => Answer::Failed(why),
        },
        Job::Create { item_type, quantity, price, currency } => {
            let Some(s) = signer else { return not_signed_in() };
            let sig = s.keys.sign_request(&s.base, &order_purpose(&item_type, quantity, price, &currency), ts);
            let body = json!({ "public_key": s.key, "timestamp": ts, "signature": sig, "item_type": item_type, "quantity": quantity, "price_per_unit": price, "currency": currency });
            match send(Method::Post, &format!("{base}/api/trade/orders"), &body) {
                Ok(_) => Answer::Done { words: t("market.orders.posted").to_string(), again: Some(item_type) },
                Err(why) => Answer::Failed(why),
            }
        }
        Job::Cancel(id) => {
            let Some(s) = signer else { return not_signed_in() };
            let sig = s.keys.sign_request(&s.base, &cancel_purpose(id), ts);
            let body = json!({ "key": s.key, "timestamp": ts, "sig": sig });
            match send(Method::Delete, &format!("{base}/api/trade/orders/{id}"), &body) {
                Ok(_) => Answer::Done { words: t("market.orders.cancelled").to_string(), again: None },
                Err(why) => Answer::Failed(why),
            }
        }
        Job::Fill(id, quantity) => {
            let Some(s) = signer else { return not_signed_in() };
            let sig = s.keys.sign_request(&s.base, &fill_purpose(id, quantity), ts);
            let body = json!({ "public_key": s.key, "timestamp": ts, "signature": sig, "quantity": quantity });
            match send(Method::Post, &format!("{base}/api/trade/orders/{id}/fill"), &body) {
                Ok(_) => Answer::Done { words: tf("market.orders.sale_recorded", &[("n", &quantity)]), again: None },
                Err(why) => Answer::Failed(why),
            }
        }
    }
}

/// Text made safe for an address's query.
fn encode(text: &str) -> String {
    url::form_urlencoded::byte_serialize(text.as_bytes()).collect()
}

fn orders(base: &str, item: String) -> Answer {
    let url = format!("{base}/api/trade/orders?item_type={}", encode(&item));
    match get(&url) {
        Ok(v) => {
            let (orders, price) = parse_orders(&v);
            Answer::Orders { item, orders, price }
        }
        Err(_) => Answer::Failed(t("market.orders.load_failed").to_string()),
    }
}

/// A GET, its JSON answer, or the words for why not.
fn get(url: &str) -> Result<Value, String> {
    let result = crate::net::http::get(url).keep_refusals().within(std::time::Duration::from_secs(30)).call();
    answer(result)
}

/// A write's method.
#[derive(Clone, Copy)]
enum Method {
    Post,
    Delete,
}

/// A POST or DELETE with a JSON body.
fn send(method: Method, url: &str, body: &Value) -> Result<Value, String> {
    let text = body.to_string();
    let result = match method {
        Method::Delete => crate::net::http::delete(url).keep_refusals().within(std::time::Duration::from_secs(30)).header("Content-Type", "application/json").send(text.as_str()),
        Method::Post => crate::net::http::post(url).keep_refusals().within(std::time::Duration::from_secs(30)).header("Content-Type", "application/json").send(text.as_str()),
    };
    answer(result)
}

/// The server's JSON, or its own words for a refusal (`message`, or the text it sent), or that it
/// could not be reached.
fn answer(result: Result<crate::net::http::Response, ureq::Error>) -> Result<Value, String> {
    match crate::net::http::refusal(result) {
        Ok(resp) => {
            let text = resp.into_body().read_to_string().unwrap_or_default();
            Ok(serde_json::from_str(&text).unwrap_or(Value::Null))
        }
        Err(crate::net::http::Failed::Refused(_, r)) => {
            let text = crate::net::http::text(r).unwrap_or_default();
            let why = serde_json::from_str::<Value>(&text).ok().and_then(|v| v.get("message").and_then(Value::as_str).map(str::to_string)).unwrap_or_else(|| text.trim().to_string());
            Err(tf("market.orders.error", &[("why", &why)]))
        }
        Err(_) => Err(t("market.orders.network_error").to_string()),
    }
}

/// Read what came back since the last frame, every answer in.
fn drain(state: &GuiState) {
    let answers: Vec<Answer> = with_state(|s| {
        let mut got = Vec::new();
        s.pending.retain(|rx| match rx.try_recv() {
            Ok(a) => {
                got.push(a);
                false
            }
            Err(TryRecvError::Empty) => true,
            Err(TryRecvError::Disconnected) => false,
        });
        got
    });
    for answer in answers {
        let mut again = None;
        with_state(|s| match answer {
            Answer::Orders { item, orders, price } => {
                s.shown_item = Some(item);
                s.orders = orders;
                s.market_price = price;
            }
            Answer::Done { words, again: a } => {
                s.status = words;
                again = a.or_else(|| s.shown_item.clone());
                s.history_asked = false;
            }
            Answer::History(h) => s.history = h,
            Answer::Failed(why) => s.status = why,
        });
        if let Some(item) = again {
            with_state(|s| s.search = item.clone());
            start(state, Job::Orders(item));
        }
    }
}

/// The sell orders, under the trades on Play's Market: find, buy, post, take down, and what you
/// bought and sold.
pub fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    drain(state);
    let busy = with_state(|s| !s.pending.is_empty());
    if busy {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
    }
    let me = state.profile.profile_public_key.clone();
    let signed_in = signer(state).is_some();
    if signed_in && !with_state(|s| s.history_asked) {
        with_state(|s| s.history_asked = true);
        start(state, Job::History);
    }

    ui.label(RichText::new(t("market.orders.tab")).size(theme.font_size_heading).strong().color(theme.text_primary()));
    widgets::glossary_words(ui, theme, t_marked("market.orders.tab_hint"), theme.font_size_small, theme.text_secondary());
    ui.add_space(theme.spacing_xs);

    // Find.
    let mut search = with_state(|s| s.search.clone());
    let mut go = false;
    ui.horizontal(|ui| {
        let r = crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut search).hint_text(t("market.orders.item_placeholder")).desired_width(240.0)).hint("market.orders.item_hint");
        go = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        go |= widgets::Button::primary(t("market.orders.search")).hint("market.orders.search_hint").show(ui, theme);
    });
    with_state(|s| s.search = search.clone());
    if go && !search.trim().is_empty() {
        start(state, Job::Orders(search.trim().to_string()));
    }
    let status = with_state(|s| s.status.clone());
    if !status.is_empty() {
        ui.label(RichText::new(status).size(theme.font_size_small).color(theme.text_secondary()));
    }

    // The open orders for the item last found.
    let (shown, orders, price) = with_state(|s| (s.shown_item.clone(), s.orders.clone(), s.market_price));
    match &shown {
        None => {
            widgets::glossary_words(ui, theme, t_marked("market.orders.search_first"), theme.font_size_small, theme.text_muted());
        }
        Some(item) => {
            if let Some(p) = price {
                ui.label(RichText::new(tf("market.orders.last_price", &[("item", item), ("price", &format!("{p:.2}"))])).size(theme.font_size_small).color(theme.text_secondary()));
            }
            if orders.is_empty() {
                ui.label(RichText::new(tf("market.orders.none_for", &[("item", item)])).size(theme.font_size_small).color(theme.text_muted()));
            } else {
                order_rows(ui, theme, state, &orders, &me, signed_in);
            }
        }
    }
    ui.add_space(theme.spacing_sm);

    // Post one.
    if signed_in {
        create_form(ui, theme, state);
    } else {
        ui.label(RichText::new(t("market.orders.not_signed_in_app")).size(theme.font_size_small).color(theme.text_muted()));
    }

    // What you bought and sold.
    let history = with_state(|s| s.history.clone());
    egui::CollapsingHeader::new(RichText::new(t("market.orders.history_title")).color(theme.text_secondary()).size(theme.font_size_small))
        .id_salt("game_market_order_history")
        .default_open(false)
        .show(ui, |ui| {
            if history.is_empty() {
                ui.label(RichText::new(t("market.orders.history_empty")).color(theme.text_muted()).size(theme.font_size_small));
                return;
            }
            egui::Grid::new("game_market_sales").striped(true).spacing([theme.spacing_md, theme.row_gap]).show(ui, |ui| {
                for k in ["market.orders.col_date", "market.orders.col_item", "market.orders.col_count", "market.orders.col_price", "market.orders.col_total", "market.orders.col_role"] {
                    ui.label(RichText::new(t(k)).strong().size(theme.font_size_small));
                }
                ui.end_row();
                for h in &history {
                    ui.label(crate::gui::pages::chat::format_date_minute(h.at_ms.max(0) as u64));
                    ui.label(&h.item_type);
                    ui.label(h.quantity.to_string());
                    ui.label(format!("{:.2}", h.price));
                    ui.label(format!("{:.2}", h.total));
                    ui.label(t(if h.bought { "market.orders.role_bought" } else { "market.orders.role_sold" }));
                    ui.end_row();
                }
            });
        })
        .header_response
        .hint("market.orders.history_hint");
}

/// The open orders as a table: seller, item, left, price, currency, total, and Buy (with how many)
/// or, on your own, Cancel order (pressed twice).
fn order_rows(ui: &mut Ui, theme: &Theme, state: &GuiState, orders: &[Order], me: &str, signed_in: bool) {
    let mut job = None;
    egui::Grid::new("game_market_orders").striped(true).spacing([theme.spacing_md, theme.row_gap]).show(ui, |ui| {
        for k in ["market.orders.col_seller", "market.orders.col_item", "market.orders.col_qty", "market.orders.col_price", "market.orders.col_currency", "market.orders.col_total"] {
            ui.label(RichText::new(t(k)).strong().size(theme.font_size_small));
        }
        ui.label("");
        ui.end_row();
        for o in orders {
            let mine = !me.is_empty() && o.seller_key == me;
            let seller = humanity_core::text::prefix(&o.seller_key, 12).to_string();
            ui.label(if mine { humanity_core::i18n::aside(&seller, t("market.orders.you")) } else { seller });
            ui.label(if o.item_id.is_empty() { o.item_type.clone() } else { humanity_core::i18n::aside(&o.item_type, &o.item_id) });
            ui.label(format!("{}/{}", o.remaining, o.quantity));
            ui.label(format!("{:.2}", o.price));
            ui.label(&o.currency);
            ui.label(format!("{:.2}", o.remaining as f64 * o.price));
            ui.horizontal(|ui| {
                if mine {
                    let armed = with_state(|s| s.confirm_cancel == Some(o.id));
                    let words = if armed { t("market.orders.cancel_confirm_button") } else { t("market.orders.cancel") };
                    if widgets::Button::secondary(words).hint("market.orders.cancel_hint").show(ui, theme) {
                        if armed {
                            with_state(|s| s.confirm_cancel = None);
                            job = Some(Job::Cancel(o.id));
                        } else {
                            with_state(|s| s.confirm_cancel = Some(o.id));
                        }
                    }
                } else if signed_in {
                    let mut qty = with_state(|s| s.buy_qty.iter().find(|(id, _)| *id == o.id).map(|(_, q)| q.clone()).unwrap_or_else(|| o.remaining.to_string()));
                    crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut qty).desired_width(48.0)).hint("market.orders.buy_qty_hint");
                    with_state(|s| match s.buy_qty.iter_mut().find(|(id, _)| *id == o.id) {
                        Some(row) => row.1 = qty.clone(),
                        None => s.buy_qty.push((o.id, qty.clone())),
                    });
                    if widgets::Button::primary(t("market.orders.buy")).hint("market.orders.buy_hint").show(ui, theme) {
                        match qty.trim().parse::<i64>() {
                            Ok(n) if n > 0 && n <= o.remaining => job = Some(Job::Fill(o.id, n)),
                            _ => with_state(|s| s.status = t("market.orders.bad_quantity").to_string()),
                        }
                    }
                }
            });
            ui.end_row();
        }
    });
    if let Some(j) = job {
        start(state, j);
    }
}

/// Post a sell order: the item type, how many, the price of one, the currency.
fn create_form(ui: &mut Ui, theme: &Theme, state: &GuiState) {
    let currencies = currencies();
    let (mut item, mut qty, mut price, mut currency) = with_state(|s| (s.form_item.clone(), s.form_qty.clone(), s.form_price.clone(), s.form_currency.clone()));
    if !currencies.iter().any(|c| c.id == currency) {
        currency = currencies[0].id.clone();
    }
    let mut post = false;
    egui::CollapsingHeader::new(RichText::new(t("market.orders.create_title")).color(theme.text_secondary()).size(theme.font_size_small))
        .id_salt("game_market_post_order")
        .default_open(false)
        .show(ui, |ui| {
            widgets::form_row(ui, theme, t("market.orders.item_type"), |ui| {
                crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut item).hint_text(t("market.orders.item_placeholder")).desired_width(220.0)).hint("market.orders.item_type_hint");
            });
            widgets::form_row(ui, theme, t("market.orders.quantity"), |ui| {
                crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut qty).desired_width(80.0)).hint("market.orders.quantity_hint");
            });
            widgets::form_row(ui, theme, t("market.orders.price_per_unit"), |ui| {
                crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut price).desired_width(80.0)).hint("market.orders.price_hint");
            });
            widgets::form_row(ui, theme, t("market.orders.currency"), |ui| {
                let _ = widgets::with_hint(ui, "market.orders.currency_hint", |ui| {
                    let shown = currencies.iter().find(|c| c.id == currency).map(Currency::words).unwrap_or_else(|| currency.clone());
                    egui::ComboBox::from_id_salt("game_market_currency").selected_text(shown).show_ui(ui, |ui| {
                        for c in &currencies {
                            ui.selectable_value(&mut currency, c.id.clone(), c.words());
                        }
                    })
                });
            });
            post = widgets::Button::primary(t("market.orders.post")).hint("market.orders.post_hint").show(ui, theme);
        })
        .header_response
        .hint("market.orders.create_hint");
    with_state(|s| {
        s.form_item = item.clone();
        s.form_qty = qty.clone();
        s.form_price = price.clone();
        s.form_currency = currency.clone();
    });
    if !post {
        return;
    }
    let item = item.trim().to_string();
    let quantity = qty.trim().parse::<i64>().unwrap_or(0);
    let price: f64 = price.trim().parse().unwrap_or(0.0);
    let refuse = |key: &'static str| with_state(|s| s.status = t(key).to_string());
    if item.is_empty() {
        refuse("market.orders.item_needed");
    } else if quantity <= 0 {
        refuse("market.orders.qty_positive");
    } else if !price.is_finite() || price <= 0.0 {
        refuse("market.orders.price_positive");
    } else {
        start(state, Job::Create { item_type: item, quantity, price, currency });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The purposes are the relay's own, byte for byte, so a signature the desktop makes is one the
    /// relay checks (src/relay/api_market.rs `trade_order_purpose`, `cancel_trade_order`,
    /// `fill_trade_order`).
    #[test]
    fn the_purposes_are_the_relays() {
        assert_eq!(order_purpose("wood", 5, 2.5, "credits"), "trade_order\nwood\n\n5\n2.5\ncredits");
        assert_eq!(order_purpose("iron", 1, 1.0, "SOL"), "trade_order\niron\n\n1\n1\nSOL", "a whole price prints as the relay's f64 does");
        assert_eq!(cancel_purpose(42), "cancel_order\n42");
        assert_eq!(fill_purpose(7, 3), "fill_order\n7\n3");
    }

    /// The server's answers read into rows; an unreadable row is left out, not shown half empty.
    #[test]
    fn the_answers_read() {
        let v = json!({ "item_type": "wood", "market_price": 2.0, "orders": [
            { "id": 1, "seller_key": "abc", "item_type": "wood", "item_id": "", "quantity": 10, "remaining_qty": 4, "price_per_unit": 2.5, "currency": "credits", "status": "open", "created_at": 0 },
            { "id": "bad" }
        ]});
        let (orders, price) = parse_orders(&v);
        assert_eq!(price, Some(2.0));
        assert_eq!(orders.len(), 1);
        assert_eq!((orders[0].id, orders[0].remaining, orders[0].price), (1, 4, 2.5));
        let h = json!([
            { "buyer_key": "me", "item_type": "wood", "quantity": 2, "price_per_unit": 2.5, "total_price": 5.0, "timestamp": 1_700_000_000_000_i64 },
            { "buyer_key": "them", "item_type": "iron", "quantity": 1, "price_per_unit": 3.0, "total_price": 3.0, "timestamp": 0 }
        ]);
        let sales = parse_history(&h, "me");
        assert!(sales[0].bought && !sales[1].bought);
    }

    /// The shipped currencies file reads, lists credits, and every label it names has its words.
    #[test]
    fn the_shipped_currencies_read() {
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/market/order_currencies.json")).expect("read data/market/order_currencies.json");
        let list = parse_currencies(&text);
        assert!(list.iter().any(|c| c.id == "credits"), "credits is offered: {list:?}");
        for c in &list {
            if let Some(key) = &c.label {
                assert!(humanity_core::i18n::has(key), "{key} has its words in en.json");
            }
        }
        assert!(parse_currencies("not json").is_empty() && parse_currencies("{}").is_empty());
    }
}
