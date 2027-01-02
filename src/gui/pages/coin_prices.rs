//! What a coin traded for, in the report of "Check a coin" (2027-01-01, docs/design/price-chart.md, rung 3): a chart under
//! the coin's name, beside the notice that says who here earns from it. The operator: "Can we show a chart? Can we add the
//! chart? People really seem to like the candles and stuff."
//!
//! The app asks its own server (`POST /api/v2/coin/prices`), which reads the trades from Solana (src/relay/coin_trades.rs);
//! the question holds the coin and the stretch of time, and nothing about the person. It goes out while the report of that
//! coin is on screen, and again once a minute. Where there is no chart the page says why, in one line.
//!
//! The website's twin is web/shared/coin-prices.js.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use egui::{RichText, Ui};
use humanity_core::i18n::{t, tf};
use humanity_protocol::candles::Series;
use serde::Deserialize;
use serde_json::{json, Value};

use super::coin_check::AGAIN;
use crate::gui::theme::Theme;
use crate::gui::widgets::candle_chart::{self, moment_words, Chart, Look};

const WAIT: Duration = Duration::from_secs(30);
/// How soon to ask again while the server reads a coin's first trades.
const SOON: Duration = Duration::from_secs(15);

/// The prices of a stretch of time, as the server tells them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Past {
    pub series: Series,
    /// The first moment anything is known of, Unix seconds.
    pub since: i64,
    /// From when every trade was read; before that there are single prices.
    pub each: Option<i64>,
    /// How many of the coin there are.
    pub coins: f64,
}

/// Why there are none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// The server's owner named no Solana server.
    NoServer,
    /// It follows as many coins as it can.
    Full,
    /// Its first trades are being read.
    Reading,
    /// Nowhere known to read a price, or a server older than the chart. The report says what it says of the price.
    NoChart,
    NoAnswer,
}

/// The chart of the coin shown.
#[derive(Default)]
pub struct CoinPrices {
    /// The coin it is of.
    coin: String,
    look: Look,
    asked: Option<Receiver<Result<Past, Why>>>,
    told: Option<Result<Past, Why>>,
    /// When it was last asked about.
    read: Option<Instant>,
}

impl CoinPrices {
    /// With what is known already, for a picture or a test.
    #[cfg(test)]
    pub fn told(coin: &str, told: Result<Past, Why>) -> Self {
        Self { coin: coin.into(), told: Some(told), read: Some(Instant::now()), ..Self::default() }
    }

    fn age(&self, now: i64) -> i64 {
        self.told.as_ref().and_then(|told| told.as_ref().ok()).map_or(0, |past| (now - past.since).max(0))
    }

    /// Take in an answer that has come. One that did not come leaves the older prices where they are.
    fn listen(&mut self) {
        let came = match self.asked.as_ref().map(Receiver::try_recv) {
            Some(Ok(came)) => came,
            Some(Err(TryRecvError::Disconnected)) => Err(Why::NoAnswer),
            Some(Err(TryRecvError::Empty)) | None => return,
        };
        self.asked = None;
        if came.is_ok() || !matches!(self.told, Some(Ok(_))) {
            self.told = Some(came);
        }
    }

    /// Ask for the stretch and the step the person looks at, on a thread of its own.
    fn ask(&mut self, ctx: &egui::Context, server: Option<&str>, now: i64) {
        self.read = Some(Instant::now());
        let Some(server) = server else {
            if self.told.is_none() {
                self.told = Some(Err(Why::NoAnswer));
            }
            return;
        };
        let (range, step) = self.look.wants(self.age(now));
        let asked = json!({ "address": self.coin, "range": range, "step": step });
        let (tell, told) = std::sync::mpsc::channel();
        let (ctx, server) = (ctx.clone(), server.to_string());
        std::thread::spawn(move || {
            let _ = tell.send(ask(&server, &asked)); // nobody listens any more once another stretch is asked for
            ctx.request_repaint();
        });
        self.asked = Some(told);
    }
}

/// Ask the server at `origin`. Blocks: called on a thread of its own.
fn ask(origin: &str, asked: &Value) -> Result<Past, Why> {
    use crate::net::http::{self, Failed, RequestExt};
    let sent = http::post(&format!("{origin}/api/v2/coin/prices")).header("Content-Type", "application/json").keep_refusals().within(WAIT).send(asked.to_string());
    match http::refusal(sent) {
        Ok(answer) => read(&http::text(answer).map_err(|_| Why::NoAnswer)?),
        // Turned off, or a server that does not know the question.
        Err(Failed::Refused(403..=405, _)) => Err(Why::NoChart),
        Err(_) => Err(Why::NoAnswer),
    }
}

/// What the server wrote.
pub(super) fn read(answer: &str) -> Result<Past, Why> {
    let mut answer: Value = serde_json::from_str(answer).map_err(|_| Why::NoAnswer)?;
    let result = answer.get_mut("result").map(Value::take).unwrap_or_default();
    match result["why"].as_str() {
        Some("no_server") => Err(Why::NoServer),
        Some("full") => Err(Why::Full),
        Some("reading") => Err(Why::Reading),
        Some("no_price") => Err(Why::NoChart),
        Some(_) => Err(Why::NoAnswer),
        None => serde_json::from_value::<Past>(result).ok().filter(|past| past.series.sound()).ok_or(Why::NoAnswer),
    }
}

/// Draw it, or why there is none, and see to it that it is asked for. `server` is the one this app is on.
pub(super) fn show(ui: &mut Ui, theme: &Theme, prices: &mut CoinPrices, server: Option<&str>, coin: &str) {
    if prices.coin != coin {
        *prices = CoinPrices { coin: coin.into(), ..CoinPrices::default() };
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs() as i64);
    prices.listen();
    let wait = if matches!(prices.told, Some(Err(Why::Reading))) { SOON } else { AGAIN };
    let left = prices.read.map_or(Duration::ZERO, |then| wait.saturating_sub(then.elapsed()));
    if prices.asked.is_none() && !ui.input(|i| i.viewport().minimized == Some(true)) {
        if left.is_zero() {
            prices.ask(ui.ctx(), server, now);
        } else {
            ui.ctx().request_repaint_after(left);
        }
    }
    if matches!(prices.told, Some(Err(Why::NoChart))) {
        return;
    }
    ui.separator();
    ui.label(RichText::new(t("coin_check.past.title")).size(theme.font_size_body).color(theme.text_strong()));
    let line = |ui: &mut Ui, words: &str| {
        ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_primary()));
    };
    let age = prices.age(now);
    let offset = |at: i64| super::calendar::zone_offset(at * 1_000);
    let mut another = false;
    match &prices.told {
        None => line(ui, t("chart.waiting")),
        Some(Err(Why::NoServer)) => line(ui, t("coin_check.past.no_server")),
        Some(Err(Why::Full)) => line(ui, t("coin_check.past.full")),
        Some(Err(Why::Reading)) => line(ui, t("coin_check.past.reading")),
        Some(Err(Why::NoAnswer | Why::NoChart)) => line(ui, t("chart.no_answer")),
        Some(Ok(past)) => {
            let chart = Chart {
                label: t("coin_check.past.title"),
                series: Ok(&past.series),
                age,
                coins: past.coins,
                money: &|number| format!("${number}"),
                offset: &offset,
            };
            another = candle_chart::show(ui, theme, "coin_prices", &mut prices.look, &chart);
            let each = past.each.unwrap_or(past.since);
            let mut from = tf("coin_check.past.since", &[("time", &moment_words(each, &offset))]);
            if past.since < each {
                from = format!("{from} {}", tf("coin_check.past.before", &[("since", &moment_words(past.since, &offset))]));
            }
            ui.label(RichText::new(from).size(theme.font_size_small).color(theme.text_muted()));
        }
    }
    if another {
        prices.ask(ui.ctx(), server, now);
    }
}
