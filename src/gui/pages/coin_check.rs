//! Check a coin (2026-12-22, step 4 of docs/design/money-page.md; docs/design/coin-check.md): paste any
//! coin's address, and see what the Solana blockchain says about who can change it. Nothing here needs a
//! key or an account. It is a bar on the Donate page, under the Money part, closed until it is pressed
//! (since 2027-01-01; on the Wallet page before, which left that day: docs/design/wallet.md).
//!
//! The app asks its own server (`POST /api/v2/coin/check`), which reads Solana; the app never
//! does. The question holds the address and nothing about the person. It goes out when they press Check, and
//! once by itself: the checker opens on an example, a coin named in data/coins/known_programs.json, whose
//! facts are asked for when the bar is opened and never before. The operator, 2026-12-23: "I figure we
//! default to me and explaining what people are looking at. Then they can click to search a new CA and the
//! data for the CA comes up."
//!
//! What is shown is read again about once a minute while somebody can see it, so that the price is a recent one:
//! not on another page, nor in a closed bar or a window put away. The server keeps what it read for a minute too, so
//! Solana is asked once however many people look. The website's twin is web/shared/coin-check.js.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use egui::{RichText, Ui};
use humanity_core::i18n::{self, t, tf};
use humanity_protocol::coin_facts::{self, KnownPrograms, Report};
use serde_json::{json, Value};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint, TouchField};
use crate::gui::{GuiPage, GuiState, How};

/// Long enough for a server where others are being answered first, which gives up after 24 seconds.
const WAIT: Duration = Duration::from_secs(30);
/// How long after a reading the coin shown is read again.
pub(super) const AGAIN: Duration = Duration::from_secs(60);

/// What the checker remembers while the app runs.
#[derive(Default)]
pub struct CoinCheck {
    /// Whether the bar is open. [`open`] sets it.
    pub open: bool,
    /// What stands in the box.
    pub address: String,
    /// The coin being read, and where its answer comes from.
    asked: Option<(String, Receiver<Answered>)>,
    pub told: Option<Answered>,
    /// When the coin shown was last asked about.
    pub(super) read: Option<Instant>,
    /// Its next reading, on its way.
    again: Option<Receiver<Answered>>,
    /// Whether the last try to read it again failed.
    not_fresh: bool,
    /// What it traded for (coin_prices.rs).
    pub prices: super::coin_prices::CoinPrices,
    /// The coin the checker opens on; empty for none.
    pub example: String,
    /// The words that say who here earns from which coin, when they tell of the example too.
    line: Option<String>,
}

/// A report, or why there is none.
pub type Answered = Result<Report, NotChecked>;

/// Why a coin was not checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotChecked {
    NotAnAddress,
    /// The app is on no server that could be asked.
    NoServer,
    /// The server's owner turned this off.
    Off,
    /// The server is older than the checker.
    NotThere,
    TooMany,
    /// The server is there, and Solana did not answer it.
    SolanaSilent,
    Unreachable,
}

impl NotChecked {
    fn words(self) -> &'static str {
        match self {
            NotChecked::NotAnAddress => t("coin_check.not_address"),
            NotChecked::NoServer => t("coin_check.not_connected"),
            NotChecked::Off => t("coin_check.off"),
            NotChecked::NotThere => t("coin_check.not_here"),
            NotChecked::TooMany => t("coin_check.too_many"),
            NotChecked::SolanaSilent => t("coin_check.solana_silent"),
            NotChecked::Unreachable => t("coin_check.unreachable"),
        }
    }

    /// From the server's refusal: its code and what it wrote.
    fn from_refusal(code: u16, answer: &str) -> Self {
        let error = serde_json::from_str::<Value>(answer).ok().and_then(|v| Some(v.get("error")?.as_str()?.to_string()));
        match (code, error.as_deref()) {
            (403, Some("feature_disabled")) => NotChecked::Off,
            (_, Some("bad_question")) => NotChecked::NotAnAddress,
            (_, Some("solana_unreachable" | "solana_refused")) => NotChecked::SolanaSilent,
            (429, _) => NotChecked::TooMany,
            // A server that does not know the question refuses it before it gets to words of its own.
            (400 | 404 | 405 | 422, None) => NotChecked::NotThere,
            _ => NotChecked::Unreachable,
        }
    }
}

/// Ask the server at `origin` about a coin. Blocks: called on a thread of its own.
fn ask(origin: &str, address: &str) -> Answered {
    use crate::net::http::{self, Failed, RequestExt};
    let asked = json!({ "address": address }).to_string();
    let sent = http::post(&format!("{origin}/api/v2/coin/check")).header("Content-Type", "application/json").keep_refusals().within(WAIT).send(asked);
    match http::refusal(sent) {
        Ok(answer) => {
            let answer = http::text(answer).map_err(|_| NotChecked::Unreachable)?;
            let mut answer: Value = serde_json::from_str(&answer).map_err(|_| NotChecked::NotThere)?;
            let report: Report = serde_json::from_value(answer["result"].take()).map_err(|_| NotChecked::NotThere)?;
            // Of the coin asked about, or it is no answer.
            if report.address != address {
                return Err(NotChecked::NotThere);
            }
            Ok(report)
        }
        Err(Failed::Refused(code, answer)) => Err(NotChecked::from_refusal(code, &http::text(answer).unwrap_or_default())),
        Err(Failed::Unreached(_)) => Err(NotChecked::Unreachable),
    }
}

/// The address of the server this app is on.
fn server(state: &GuiState) -> Option<String> {
    let on = if state.chat.connected_server_url.is_empty() { &state.servers.server_url } else { &state.chat.connected_server_url };
    super::chat::channel_link::server_origin(on)
}

/// Show the checker. With nothing typed or read yet it holds the example, whose facts are asked for now.
/// Whatever the person put in the box stays, however often the bar is closed.
pub fn open(ctx: &egui::Context, state: &mut GuiState) {
    // Read at every opening, so an edit of the file shows at the next one.
    let data = humanity_core::storage::data_dir();
    let known = humanity_core::embedded_data::load_text_or_embedded(&data, coin_facts::KNOWN_PROGRAMS, KnownPrograms::parse).unwrap_or_default();
    open_with(ctx, state, &known);
}

/// [`open`], with what the file says.
pub(super) fn open_with(ctx: &egui::Context, state: &mut GuiState, known: &KnownPrograms) {
    let check = &mut state.market.coin_check;
    check.open = true;
    check.example = known.example().unwrap_or_default().to_string();
    check.line = known.line_with_example().filter(|key| key.starts_with("coin_check.") && i18n::has(key)).map(String::from);
    if check.asked.is_none() && check.told.is_none() && check.address.trim().is_empty() {
        check.address = check.example.clone();
    }
    // Asked again when it did not come the last time.
    if check.holds_the_example() && check.asked.is_none() && !matches!(check.told, Some(Ok(_))) {
        start(ctx, state);
    }
}

impl CoinCheck {
    fn holds_the_example(&self) -> bool {
        !self.example.is_empty() && self.address.trim() == self.example
    }
}

fn start(ctx: &egui::Context, state: &mut GuiState) {
    let origin = server(state);
    let check = &mut state.market.coin_check;
    let address = check.address.trim().to_string();
    (check.asked, check.again) = (None, None); // nobody waits for the last one any more
    if coin_facts::key(&address).is_none() {
        check.told = Some(Err(NotChecked::NotAnAddress));
        return;
    }
    let Some(origin) = origin else {
        check.told = Some(Err(NotChecked::NoServer));
        return;
    };
    (check.told, check.read, check.not_fresh) = (None, None, false);
    check.asked = Some((address.clone(), on_its_way(ctx, origin, address)));
}

/// Ask on a thread of its own, and wake the page when the answer is there.
fn on_its_way(ctx: &egui::Context, origin: String, address: String) -> Receiver<Answered> {
    let (tell, told) = std::sync::mpsc::channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let _ = tell.send(ask(&origin, &address)); // nobody listens any more once another is asked about
        ctx.request_repaint();
    });
    told
}

/// What has come of a question, if anything has.
fn come(answer: &Receiver<Answered>) -> Option<Answered> {
    match answer.try_recv() {
        Ok(told) => Some(told),
        Err(TryRecvError::Disconnected) => Some(Err(NotChecked::Unreachable)),
        Err(TryRecvError::Empty) => None,
    }
}

/// Take in an answer that has come.
fn listen(state: &mut GuiState) {
    let check = &mut state.market.coin_check;
    if let Some(told) = check.asked.as_ref().and_then(|(_, answer)| come(answer)) {
        (check.asked, check.told, check.read) = (None, Some(told), Some(Instant::now()));
    }
    if let Some(told) = check.again.as_ref().and_then(come) {
        check.again = None;
        check.not_fresh = told.is_err();
        if told.is_ok() {
            check.told = Some(told); // else the older answers stay, with the time they carry
        }
    }
}

/// Read the coin shown again when the last reading is a minute old. Called while the checker is drawn, and
/// so not while it cannot be seen.
fn keep_fresh(ctx: &egui::Context, state: &mut GuiState) {
    let origin = server(state);
    let check = &mut state.market.coin_check;
    let Some(Ok(report)) = &check.told else { return };
    if check.again.is_some() || ctx.input(|i| i.viewport().minimized == Some(true)) {
        return;
    }
    let left = AGAIN.saturating_sub(check.read.get_or_insert_with(Instant::now).elapsed());
    if !left.is_zero() {
        ctx.request_repaint_after(left);
        return;
    }
    check.read = Some(Instant::now());
    match origin {
        Some(origin) => check.again = Some(on_its_way(ctx, origin, report.address.clone())),
        None => check.not_fresh = true,
    }
}

/// The bar on the Donate page, and the checker under it while it is open.
pub fn section(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let is_open = state.market.coin_check.open;
    if super::money::row(ui, theme, "check_a_coin", is_open, t("coin_check.title"), "", t("coin_check.bar"), None, "coin_check.tab_hint") {
        if is_open {
            state.market.coin_check.open = false;
        } else {
            open(ui.ctx(), state);
        }
    }
    if state.market.coin_check.open {
        ui.add_space(theme.spacing_sm);
        draw(ui, theme, state);
    }
}

fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    listen(state);
    keep_fresh(ui.ctx(), state);
    let mut go = false;
    widgets::card(ui, theme, |ui| {
        widgets::glossary_text(ui, theme, "coin_check.intro");
        ui.add_space(theme.spacing_xs);
        let line = state.market.coin_check.line.as_deref().map_or(t("coin_check.maker"), i18n::t_dyn);
        ui.label(RichText::new(line).size(theme.font_size_body).color(theme.text_primary()));
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("coin_check.address")).size(theme.font_size_body).color(theme.text_secondary()));
        let check = &mut state.market.coin_check;
        let out = widgets::emoji::text_box::show(
            egui::TextEdit::singleline(&mut check.address).touch(ui)
                .desired_width(f32::INFINITY)
                .hint_text(t("coin_check.address_placeholder"))
                .layouter(&mut widgets::emoji::text_box::one_line),
            ui,
        );
        widgets::emoji::text_box::select_all_on_entry(ui.ctx(), &out);
        let field = out.response.response.hint("coin_check.address_hint");
        crate::gui::visible_area::keep_in_view(ui, &field);
        go = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.add_space(theme.spacing_sm);
        // The one being read is not asked about twice. Another one is, and the first is let go.
        let busy = check.asked.as_ref().is_some_and(|(address, _)| address == check.address.trim());
        ui.horizontal_wrapped(|ui| {
            go |= widgets::Button::primary(t("coin_check.check")).hint("coin_check.check_hint").disabled(busy).show(ui, theme);
            if widgets::Button::secondary(t("coin_check.another")).hint("coin_check.another_hint").show(ui, theme) {
                check.address.clear();
                if matches!(check.told, Some(Err(_))) {
                    check.told = None; // it was about the address that is gone
                }
                field.request_focus();
            }
        });
        go &= !busy;
        if check.holds_the_example() {
            ui.label(RichText::new(t("coin_check.example")).size(theme.font_size_body).color(theme.text_primary()));
        }
        if check.asked.is_some() {
            ui.label(RichText::new(t("coin_check.checking")).size(theme.font_size_body).color(theme.text_secondary()));
        }
        if let Some(Err(why)) = &check.told {
            ui.label(RichText::new(why.words()).size(theme.font_size_body).color(theme.text_primary()));
        }
    });
    if go {
        start(ui.ctx(), state);
    }
    ui.add_space(theme.spacing_md);
    let mut instead = None;
    let mut wrong = false;
    let on = server(state);
    let check = &mut state.market.coin_check;
    if let Some(Ok(report)) = &check.told {
        let example = report.address == check.example;
        let fresh = if check.not_fresh {
            tf("coin_check.not_fresh", &[("time", &super::chat::format_timestamp(report.read_at))])
        } else {
            t("coin_check.kept_fresh").to_string()
        };
        widgets::card(ui, theme, |ui| {
            if example {
                ui.label(RichText::new(t("coin_check.example_told")).size(theme.font_size_body).color(theme.text_primary()));
            }
            ui.label(RichText::new(fresh).size(theme.font_size_body).color(theme.text_primary()));
            ui.add_space(theme.spacing_sm);
            widgets::coin_facts::coin_facts(ui, theme, report, |ui| super::coin_prices::show(ui, theme, &mut check.prices, on.as_deref(), &report.address));
            ui.add_space(theme.spacing_sm);
            ui.horizontal_wrapped(|ui| {
                if let Some(coin) = &report.instead {
                    if widgets::Button::secondary(t("coin_check.check_that")).hint("coin_check.check_that_hint").show(ui, theme) {
                        instead = Some(coin.clone());
                    }
                }
                wrong = widgets::Button::secondary(t("coin_check.report")).hint("coin_check.report_hint").show(ui, theme);
            });
        });
    }
    if let Some(coin) = instead {
        state.market.coin_check.address = coin;
        start(ui.ctx(), state);
    }
    if wrong {
        state.go(GuiPage::BugReport, How::From);
    }
}
