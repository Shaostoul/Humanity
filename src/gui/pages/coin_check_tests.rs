//! Check a coin as a person uses it: its bar drawn headless, as the Donate page draws it, its button pressed, a
//! stand-in server on this computer. The reports are those of tests/fixtures/coins/reports/, which the
//! decoder's own test holds to what it says of the saved accounts, and which the website's test draws too
//! (scripts/tests/coin-check-web.test.js). Every test here seen red 2026-12-22 or 2026-12-23 with what it is
//! about taken out of the page or the drawing.

use std::io::{Read, Write};

use humanity_core::i18n::{self, t, tf};
use humanity_protocol::coin_facts::{Known, KnownPrograms, Report, Say};

use super::coin_check::{self, NotChecked, AGAIN};
use super::coin_prices::{CoinPrices, Past, Why};
use crate::gui::theme::Theme;
use crate::gui::GuiState;

const COIN: &str = "AzcCv3gSfkBag43jLMsfXEv3UiHy9BDFnVDPMFVGpump";
const SAVED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/coins/reports/pump-fee-to-github.json"));

/// Another coin, with every kind of list and long addresses in it.
const ANOTHER: &str = "2b1kV6DkPAnxd5ixfnxCpjxmKwqjjaYmCZfHsFu24GXo";
const RULES: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/coins/reports/dollar-newer.json"));

fn saved() -> Report {
    serde_json::from_str(SAVED).expect("a report")
}

struct Page {
    width: f32,
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
}

impl Page {
    /// The bar open, on no server: the example it opens on is asked of nobody.
    fn open() -> Self {
        let mut page = Self::closed();
        page.press(t("coin_check.title"));
        assert!(page.state.market.coin_check.open, "a press opens it");
        page
    }

    /// The bar as the page opens, on no server.
    fn closed() -> Self {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        ctx.all_styles_mut(|s| s.animation_time = 0.0);
        let mut page = Self { width: 1200.0, ctx, theme, state: GuiState::default() };
        page.state.servers.server_url.clear();
        page.state.chat.connected_server_url.clear();
        page
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        // Tall enough to need no scrolling.
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(self.width, 5000.0))), events, ..Default::default() };
        self.ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| coin_check::section(ui, &self.theme, &mut self.state)));
        })
    }

    /// Every text on the page, from the top: where it is, and the part of the window it may be seen in.
    fn drawn(&mut self) -> Vec<(String, egui::Rect, egui::Rect)> {
        fn visit(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(String, egui::Rect, egui::Rect)>) {
            match shape {
                egui::Shape::Text(t) => {
                    let rect = t.galley.rect.translate(t.pos.to_vec2());
                    if rect.intersect(clip).is_positive() {
                        out.push((t.galley.text().to_string(), rect, clip));
                    }
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, clip, out)),
                _ => {}
            }
        }
        self.frame(Vec::new());
        self.frame(Vec::new());
        let out = self.frame(Vec::new());
        let mut found = Vec::new();
        out.shapes.iter().for_each(|cs| visit(&cs.shape, cs.clip_rect, &mut found));
        found
    }

    fn texts(&mut self) -> Vec<(String, egui::Rect)> {
        self.drawn().into_iter().map(|(text, rect, clip)| (text, rect.intersect(clip))).collect()
    }

    fn says(&mut self, words: &str) -> bool {
        self.texts().iter().any(|(text, _)| text == words)
    }

    fn press(&mut self, words: &str) -> egui::FullOutput {
        let all = self.texts();
        // The last one drawn.
        let (_, at) = all.iter().rfind(|(text, _)| text == words).unwrap_or_else(|| panic!("no {words:?} in {all:?}"));
        let (pos, button, modifiers) = (at.center(), egui::PointerButton::Primary, egui::Modifiers::default());
        self.frame(vec![egui::Event::PointerMoved(pos)]);
        self.frame(vec![egui::Event::PointerButton { pos, button, pressed: true, modifiers }]);
        self.frame(vec![egui::Event::PointerButton { pos, button, pressed: false, modifiers }])
    }

    /// Check `address` on the server at `server`, and wait for what comes of it.
    fn check(&mut self, server: &str, address: &str) {
        self.state.servers.server_url = server.into();
        self.state.market.coin_check.address = address.into();
        self.press(t("coin_check.check"));
        self.wait();
    }

    /// Until what was asked is answered, or is known not to be.
    fn wait(&mut self) {
        for _ in 0..500 {
            if self.state.market.coin_check.told.is_some() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
            self.frame(Vec::new());
        }
        panic!("no answer in ten seconds");
    }
}

/// A server on this computer that gives one answer; what it was asked comes back. Asked by nobody for a
/// minute it gives up, so that a test which waits for it fails and does not hang.
fn server(status: &'static str, body: String) -> (String, std::thread::JoinHandle<String>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let asked = std::thread::spawn(move || {
        listener.set_nonblocking(true).unwrap();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
        let mut s = loop {
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && std::time::Instant::now() < until => std::thread::sleep(std::time::Duration::from_millis(5)),
                Err(e) => panic!("the server was never asked: {e}"),
            }
        };
        s.set_nonblocking(false).unwrap();
        s.set_read_timeout(Some(std::time::Duration::from_secs(60))).unwrap();
        let mut got = Vec::new();
        let mut some = [0u8; 4096];
        loop {
            let n = s.read(&mut some).unwrap();
            got.extend_from_slice(&some[..n]);
            let text = String::from_utf8_lossy(&got).to_string();
            let whole = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                let long = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|n| n.trim().parse::<usize>().unwrap()));
                body.len() >= long.unwrap_or(0)
            });
            if whole || n == 0 {
                let _ = write!(s, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                return text;
            }
        }
    });
    (address, asked)
}

/// The words of one sentence of a report read at `when`.
fn words(say: &Say, when: &str) -> String {
    let mut gaps: Vec<(&str, &dyn std::fmt::Display)> = say.with.iter().map(|(gap, value)| (gap.as_str(), value as _)).collect();
    gaps.push(("time", &when));
    i18n::fill(i18n::t_dyn(&say.say), &gaps)
}

/// From the press to the page: the server is asked about the coin and nothing else, and everything it
/// says is there to read, the notice above all of it and the limits below.
#[test]
fn a_coins_facts_come_from_the_server_and_all_of_them_are_shown() {
    let mut page = Page::open();
    let (at, asked) = server("200 OK", format!("{{\"result\":{SAVED}}}"));
    page.check(&at, &format!(" {COIN}\n"));
    let asked = asked.join().unwrap();
    assert!(asked.starts_with("POST /api/v2/coin/check "), "{asked}");
    let body: serde_json::Value = serde_json::from_str(asked.split_once("\r\n\r\n").unwrap().1).unwrap();
    assert_eq!(body, serde_json::json!({ "address": COIN }), "the address, and nothing about who asks");

    let report = saved();
    let when = crate::gui::pages::chat::format_timestamp(report.read_at);
    let words = |say: &Say| words(say, &when);
    let mut expected = vec![words(report.notice.as_ref().unwrap()), "$HOS".into(), tf("coin_check.checked", &[("address", &COIN)])];
    for answer in &report.answers {
        expected.extend([&answer.ask].into_iter().chain(&answer.answer).chain(&answer.rows).map(words));
        expected.extend(answer.look_up.clone());
        expected.extend(answer.after.iter().chain(&answer.means).map(words));
    }
    assert!(expected.iter().any(|line| line.contains(" SOL for one coin")) && expected.iter().any(|line| line.starts_with(&format!("Read at {when} from "))), "the price is one of them, with its time");
    expected.extend([tf("coin_check.read_at", &[("time", &when)]), t("coin_check.limits").into(), t("coin_check.report").into()]);
    let texts = page.texts();
    let mut last = 0.0;
    for words in expected {
        let (_, rect) = texts.iter().find(|(text, rect)| *text == words && rect.top() >= last).unwrap_or_else(|| panic!("not shown, or not in its place: {words}"));
        last = rect.top();
    }
    assert!(!texts.iter().any(|(text, _)| text.contains("coin_facts.") || text.contains("{{")), "words, not their keys");
    assert_eq!(texts.iter().filter(|(text, _)| text == t("coin_check.part_known")).count(), report.answers.iter().filter(|a| a.known == Known::Part).count());

    let pool = report.answers.iter().find_map(|a| a.look_up.clone()).expect("the pool's address");
    let copied = page.press(t("common.copy")).platform_output.commands;
    assert!(copied.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(text) if *text == pool)), "{copied:?}");

    page.press(t("coin_check.report"));
    assert_eq!(page.state.shell.active_page, crate::gui::GuiPage::BugReport);
}

/// It opens on the example of the data file, which is asked about then: not while the bar is closed, and not a
/// second time when somebody comes back to it. Over the answers it says what one is looking at.
#[test]
fn the_checker_opens_on_its_example() {
    let mut page = Page::closed();
    let (at, asked) = server("200 OK", format!("{{\"result\":{SAVED}}}"));
    page.state.servers.server_url = at;
    assert!(page.says(t("coin_check.title")) && !page.says(t("coin_check.check")));
    assert!(page.state.market.coin_check.told.is_none() && page.state.market.coin_check.address.is_empty(), "a closed bar asks nothing");
    page.press(t("coin_check.title"));
    page.wait();
    assert!(asked.join().unwrap().contains(&format!("\"address\":\"{COIN}\"")));
    let place = |page: &mut Page, words: &str| page.texts().iter().find(|(text, _)| text == words).map(|(_, at)| at.top()).unwrap_or_else(|| panic!("not said: {words}"));
    let said: Vec<f32> = [t("coin_check.maker_example"), COIN, t("coin_check.another"), t("coin_check.example"), t("coin_check.example_told"), "$HOS"].map(|words| place(&mut page, words)).into();
    assert!(said.is_sorted(), "each under the one before: {said:?}");
    // That server is gone by now, so a second question would show.
    page.press(t("coin_check.title"));
    page.press(t("coin_check.title"));
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert!(page.says("$HOS") && matches!(page.state.market.coin_check.told, Some(Ok(_))));
}

/// The file may name no example. Then the box is empty, and nobody is asked anything.
#[test]
fn without_an_example_the_box_is_empty() {
    let mut page = Page::closed();
    coin_check::open_with(&page.ctx.clone(), &mut page.state, &KnownPrograms::default());
    assert!(page.says(t("coin_check.maker")) && !page.says(t("coin_check.example")));
    assert!(page.state.market.coin_check.told.is_none() && page.state.market.coin_check.address.is_empty());
}

/// "Check another coin" empties the box and puts the cursor in it. What is pasted there is checked, its answers
/// take the place of the example's, and it stays however often the bar is closed.
#[test]
fn another_coin_takes_the_examples_place() {
    let mut page = Page::open();
    page.state.market.coin_check.told = Some(Ok(saved()));
    assert!(page.says(t("coin_check.example_told")));
    page.press(t("coin_check.another"));
    assert_eq!(page.state.market.coin_check.address, "");
    assert!(page.says("$HOS"), "the answers stay until there are others");
    assert!(!page.says(t("coin_check.example")), "an empty box holds no example");
    page.frame(vec![egui::Event::Paste(ANOTHER.into())]);
    assert_eq!(page.state.market.coin_check.address, ANOTHER, "the cursor was in the box");
    for _ in 0..2 {
        page.press(t("coin_check.title"));
        page.press(t("coin_check.title"));
        assert_eq!(page.state.market.coin_check.address, ANOTHER, "what a person put there is theirs");
    }
    let (at, asked) = server("200 OK", format!("{{\"result\":{RULES}}}"));
    page.check(&at, ANOTHER);
    asked.join().unwrap();
    assert!(page.says("$PYUSD") && page.says(t("coin_check.maker_example")));
    for gone in ["$HOS", t("coin_check.example"), t("coin_check.example_told")] {
        assert!(!page.says(gone), "still there: {gone}");
    }
    // Emptied by hand it is empty when they come back, for the answers to their coin are still below.
    page.state.market.coin_check.address.clear();
    page.press(t("coin_check.title"));
    page.press(t("coin_check.title"));
    assert!(page.state.market.coin_check.address.is_empty() && page.says("$PYUSD"));
}

/// One press on the box selects the whole address, so that a paste replaces it. A second one puts the cursor
/// where it is.
#[test]
fn a_paste_replaces_the_address_in_the_box() {
    let mut page = Page::open();
    page.press(COIN);
    page.frame(Vec::new());
    page.frame(vec![egui::Event::Paste(ANOTHER.into())]);
    assert_eq!(page.state.market.coin_check.address, ANOTHER);
    // Later than a double click, which selects a word, and the address is one.
    for _ in 0..40 {
        page.frame(Vec::new());
    }
    page.press(ANOTHER);
    page.frame(Vec::new());
    page.frame(vec![egui::Event::Text("1".into())]);
    assert_eq!(page.state.market.coin_check.address.len(), ANOTHER.len() + 1);
}

/// When the example cannot be read that is said under its address, and nothing else is shown in its place. It is
/// asked for again the next time the checker is opened.
#[test]
fn an_example_that_did_not_come_is_said_and_asked_again() {
    let mut page = Page::closed();
    page.state.servers.server_url = "http://127.0.0.1:9".into();
    page.press(t("coin_check.title"));
    page.wait();
    let place = |page: &mut Page, words: &str| page.texts().iter().find(|(text, _)| text == words).map(|(_, at)| at.top());
    let (address, why) = (place(&mut page, COIN), place(&mut page, t("coin_check.unreachable")));
    assert!(address.expect("the box holds its address") < why.expect("why is said"));
    assert!(!page.says(t("coin_check.limits")) && !page.says(t("coin_check.example_told")), "no answers are shown");
    let (at, asked) = server("200 OK", format!("{{\"result\":{SAVED}}}"));
    page.state.servers.server_url = at;
    page.press(t("coin_check.title"));
    page.press(t("coin_check.title"));
    page.wait();
    asked.join().unwrap();
    assert!(page.says("$HOS") && !page.says(t("coin_check.unreachable")));
}

/// Nobody waits for the example to look at a coin of their own: the newest question is the one answered.
#[test]
fn a_coin_of_ones_own_does_not_wait_for_the_example() {
    let slow = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); // takes the question and never answers
    let mut page = Page::closed();
    page.state.servers.server_url = format!("http://{}", slow.local_addr().unwrap());
    page.press(t("coin_check.title"));
    assert!(page.says(t("coin_check.checking")));
    let (at, asked) = server("200 OK", format!("{{\"result\":{RULES}}}"));
    page.check(&at, ANOTHER);
    asked.join().unwrap();
    assert!(page.says("$PYUSD") && !page.says(t("coin_check.checking")));
}

/// What is shown is read again when it is a minute old, and the page stays as it is meanwhile. What does not
/// come is said, beside the older answers and their time.
#[test]
fn the_coin_shown_is_read_again_after_a_minute() {
    let mut page = Page::open();
    page.state.market.coin_check.prices = CoinPrices::told(COIN, Err(Why::NoChart)); // they are asked for too, by their own clock
    page.state.market.coin_check.told = Some(Ok(saved()));
    page.state.market.coin_check.address = "half an addr".into(); // being typed, and nobody's business
    let read_at = |page: &Page, then: u64| matches!(&page.state.market.coin_check.told, Some(Ok(report)) if report.read_at == then);
    let mut later = saved();
    later.read_at += 60_000;
    let (at, asked) = server("200 OK", format!("{{\"result\":{}}}", serde_json::to_string(&later).unwrap()));
    page.state.servers.server_url = at;
    let out = page.frame(Vec::new());
    let wait = out.viewport_output.values().map(|v| v.repaint_delay).min().unwrap();
    assert!(!asked.is_finished() && wait <= AGAIN, "it looks again by itself: {wait:?}");
    let a_minute_ago = || std::time::Instant::now().checked_sub(AGAIN);
    page.state.market.coin_check.read = a_minute_ago();
    for _ in 0..500 {
        page.frame(Vec::new());
        if read_at(&page, later.read_at) {
            break;
        }
        assert!(read_at(&page, saved().read_at), "the older answers are there until then");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(read_at(&page, later.read_at), "the newer ones took their place");
    assert!(asked.join().unwrap().contains(COIN));
    assert!(page.says(t("coin_check.kept_fresh")) && page.state.market.coin_check.address == "half an addr");
    // The server is gone now.
    page.state.market.coin_check.read = a_minute_ago();
    let not_fresh = tf("coin_check.not_fresh", &[("time", &crate::gui::pages::chat::format_timestamp(later.read_at))]);
    for _ in 0..500 {
        if page.says(&not_fresh) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(page.says(&not_fresh) && page.says("$HOS") && !page.says(t("coin_check.kept_fresh")));
}

/// A week of made-up prices up to now.
fn a_week() -> Past {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
    Past { series: humanity_protocol::candles::made_up(3_600, 168, now), since: now - 168 * 3_600, each: Some(now - 168 * 3_600), coins: 1_000_000.0 }
}

/// A day and a time, as the chart writes them.
fn day_and_time(at: i64) -> String {
    crate::gui::widgets::candle_chart::moment_words(at, &|at| super::calendar::zone_offset(at * 1_000))
}

/// What the stand-in server is asked when the page is drawn, or when `press` is pressed; it answers with `past`, and the chart
/// is there then.
fn asked_for_prices(page: &mut Page, past: &Past, press: Option<&str>) -> serde_json::Value {
    let (at, asked) = server("200 OK", serde_json::json!({ "result": { "series": past.series, "since": past.since, "each": past.each, "coins": past.coins } }).to_string());
    page.state.servers.server_url = at;
    match press {
        Some(words) => drop(page.press(words)),
        None => drop(page.frame(Vec::new())),
    }
    let asked = asked.join().unwrap();
    assert!(asked.starts_with("POST /api/v2/coin/prices "), "{asked}");
    for _ in 0..500 {
        if page.says(t("chart.key_last")) {
            return serde_json::from_str(asked.split_once("\r\n\r\n").unwrap().1).unwrap();
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("no chart in ten seconds");
}

/// What it traded for stands under the coin's name and over the first answer, with the notice of who earns from the coin
/// above it. The server is asked for the coin and a stretch of time. Red with the chart drawn after the answers.
#[test]
fn what_it_traded_for_stands_under_its_name() {
    let mut page = Page::open();
    page.state.market.coin_check.told = Some(Ok(saved()));
    let past = a_week();
    let asked = asked_for_prices(&mut page, &past, None);
    assert_eq!(asked, serde_json::json!({ "address": COIN, "range": 7 * 86_400, "step": 3_600 }), "the coin and the stretch, and nothing about who asks");
    let report = saved();
    let when = crate::gui::pages::chat::format_timestamp(report.read_at);
    let since = tf("coin_check.past.since", &[("time", &day_and_time(past.since))]);
    let texts = page.texts();
    let mut last = 0.0;
    for shown in [&words(report.notice.as_ref().unwrap(), &when), "$HOS", t("coin_check.past.title"), t("chart.all"), t("chart.key_last"), &since, &words(&report.answers[0].ask, &when)] {
        let (_, rect) = texts.iter().find(|(text, rect)| text == shown && rect.top() >= last).unwrap_or_else(|| panic!("not shown, or not in its place: {shown}"));
        last = rect.top();
    }
}

/// From when every trade was read is told, and where single prices were looked up before that, from when those are. Red with
/// the first price taken for the first trade.
#[test]
fn it_says_from_when_the_prices_are() {
    let mut page = Page::open();
    page.state.market.coin_check.told = Some(Ok(saved()));
    let mut past = a_week();
    let each = past.since + 86_400;
    let since = |at: i64| tf("coin_check.past.since", &[("time", &day_and_time(at))]);
    page.state.market.coin_check.prices = CoinPrices::told(COIN, Ok(past.clone()));
    assert!(page.says(&since(past.since)));
    past.each = Some(each);
    let both = format!("{} {}", since(each), tf("coin_check.past.before", &[("since", &day_and_time(past.since))]));
    page.state.market.coin_check.prices = CoinPrices::told(COIN, Ok(past));
    assert!(page.says(&both));
}

/// Another stretch of time is asked for at once, and not at the next minute. Red with the chart's wish not heard.
#[test]
fn another_stretch_is_asked_for_at_once() {
    let mut page = Page::open();
    page.state.market.coin_check.told = Some(Ok(saved()));
    page.state.market.coin_check.prices = CoinPrices::told(COIN, Ok(a_week()));
    page.frame(Vec::new());
    assert_eq!(asked_for_prices(&mut page, &a_week(), Some(t("chart.last_30d")))["range"], 30 * 86_400);
}

/// Where there is no chart one line says why. Of a coin whose price is nowhere known the report says so itself, and the part
/// is not there. Red with the line for a full server told of one without a Solana server.
#[test]
fn why_there_is_no_chart_is_said() {
    let mut page = Page::open();
    page.state.market.coin_check.told = Some(Ok(saved()));
    for (why, key) in [(Why::NoServer, "coin_check.past.no_server"), (Why::Full, "coin_check.past.full"), (Why::Reading, "coin_check.past.reading"), (Why::NoAnswer, "chart.no_answer")] {
        page.state.market.coin_check.prices = CoinPrices::told(COIN, Err(why));
        assert!(page.says(i18n::t_dyn(key)) && page.says(t("coin_check.past.title")) && !page.says(t("chart.candles")), "{why:?}");
    }
    page.state.market.coin_check.prices = CoinPrices::told(COIN, Err(Why::NoChart));
    assert!(!page.says(t("coin_check.past.title")) && page.says("$HOS"));
}

/// Each reason the server gives is known by its word, and what makes no sense is no answer. Red with prices taken that are
/// not sound.
#[test]
fn what_the_server_wrote_of_old_prices_is_read() {
    let unsound = r#"{"result":{"series":{"step":300,"candles":[{"at":300,"open":2.0,"high":1.0,"low":3.0,"close":2.0,"traded":1.0}],"known":[[300,600]],"prices":[],"apart":3600},"since":300,"coins":1.0}}"#;
    for (wrote, why) in [
        (r#"{"result":{"why":"no_server"}}"#, Why::NoServer),
        (r#"{"result":{"why":"full"}}"#, Why::Full),
        (r#"{"result":{"why":"reading"}}"#, Why::Reading),
        (r#"{"result":{"why":"no_price"}}"#, Why::NoChart),
        (r#"{"result":{"why":"something newer"}}"#, Why::NoAnswer),
        (r#"{"result":{"series":{},"since":1,"coins":1}}"#, Why::NoAnswer),
        (unsound, Why::NoAnswer),
        ("[]", Why::NoAnswer),
        ("no answer at all", Why::NoAnswer),
    ] {
        assert_eq!(super::coin_prices::read(wrote), Err(why), "{wrote}");
    }
    let sound = unsound.replace(r#""high":1.0,"low":3.0"#, r#""high":3.0,"low":1.0"#);
    assert_eq!(super::coin_prices::read(&sound).map(|past| (past.since, past.series.candles.len())), Ok((300, 1)));
}

/// Prices that do not come leave the older ones where they are. Red with every answer taken in.
#[test]
fn older_prices_stay_when_none_come() {
    let mut page = Page::open();
    page.state.market.coin_check.told = Some(Ok(saved()));
    page.state.market.coin_check.prices = CoinPrices::told(COIN, Ok(a_week()));
    assert!(page.says(t("chart.key_last")));
    // A server that reads them still, and then nobody at all.
    let (at, asked) = server("200 OK", r#"{"result":{"why":"reading"}}"#.into());
    page.state.servers.server_url = at;
    page.press(t("chart.last_30d"));
    assert!(asked.join().unwrap().contains("2592000"));
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(page.says(t("chart.key_last")) && !page.says(t("coin_check.past.reading")));
    page.state.servers.server_url.clear();
    page.press(t("chart.last_90d"));
    assert!(page.says(t("chart.key_last")) && !page.says(t("chart.no_answer")));
}

/// Another coin never shows the prices of the last one. Red with the chart kept when the coin changes.
#[test]
fn prices_belong_to_their_coin() {
    let mut page = Page::open();
    page.state.market.coin_check.told = Some(Ok(saved()));
    page.state.market.coin_check.prices = CoinPrices::told(COIN, Ok(a_week()));
    assert!(page.says(t("chart.key_last")));
    let mut other = saved();
    other.address = ANOTHER.into();
    page.state.market.coin_check.told = Some(Ok(other));
    assert!(!page.says(t("chart.key_last")) && page.says(t("chart.no_answer")), "on no server there is nobody to ask");
}

/// On a phone nothing runs off the side: an address is 44 letters without a space.
#[test]
fn every_line_fits_a_phone() {
    let mut page = Page::open();
    page.width = 412.0;
    for report in [SAVED, RULES] {
        let report: Report = serde_json::from_str(report).expect("a report");
        page.state.market.coin_check.prices = CoinPrices::told(&report.address, Ok(a_week()));
        page.state.market.coin_check.told = Some(Ok(report));
        let drawn = page.drawn();
        assert!(drawn.iter().any(|(text, ..)| text == t("coin_check.limits")), "the whole report is there");
        let off: Vec<_> = drawn.iter().filter(|(_, rect, clip)| rect.left() < clip.left() - 1.0 || rect.right() > clip.right() + 1.0).collect();
        assert!(off.is_empty(), "{off:?}");
    }
}

/// An answer that was not read says so, and a sentence this app does not have is not passed over.
#[test]
fn a_gap_is_shown_as_a_gap() {
    let mut page = Page::open();
    let mut report = saved();
    report.answers.truncate(2);
    report.answers[0].known = Known::No;
    report.answers[0].answer = vec![Say { say: ["coin_facts", "of_a_later_day"].join("."), with: Default::default() }];
    // Another page's words are not the checker's to say, whatever a server sends.
    report.answers[1].rows = vec![Say { say: "common.copy".into(), with: Default::default() }];
    page.state.market.coin_check.told = Some(Ok(report));
    let texts = page.texts();
    let count = |words: &str| texts.iter().filter(|(text, _)| text == words).count();
    assert_eq!((count(t("coin_check.not_known")), count(t("coin_check.newer")), count(t("common.copy"))), (1, 2, 0));
}

/// Why there is no answer, in words, for each way there can be none.
#[test]
fn why_nothing_was_checked_is_said() {
    let mut page = Page::open();
    page.check("http://127.0.0.1:9", "not an address");
    assert_eq!(page.state.market.coin_check.told, Some(Err(NotChecked::NotAnAddress)), "found here, and nobody is asked");
    assert!(page.says(t("coin_check.not_address")));
    page.check("", COIN);
    assert!(page.says(t("coin_check.not_connected")));
    let about_another = SAVED.replace(COIN, "So11111111111111111111111111111111111111112");
    for (status, body, says) in [
        ("403 Forbidden", "{\"error\":\"feature_disabled\"}".to_string(), "coin_check.off"),
        ("400 Bad Request", "{\"error\":\"bad_question\"}".into(), "coin_check.not_address"),
        ("429 Too Many Requests", "Too Many Requests".into(), "coin_check.too_many"),
        ("502 Bad Gateway", "{\"error\":\"solana_unreachable\"}".into(), "coin_check.solana_silent"),
        ("422 Unprocessable Entity", "{\"error\":\"solana_refused\"}".into(), "coin_check.solana_silent"),
        ("422 Unprocessable Entity", "unknown variant `coin`".into(), "coin_check.not_here"),
        ("404 Not Found", "".into(), "coin_check.not_here"),
        ("502 Bad Gateway", "<html>".into(), "coin_check.unreachable"),
        ("200 OK", format!("{{\"result\":{about_another}}}"), "coin_check.not_here"),
    ] {
        let (at, asked) = server(status, body);
        page.check(&at, COIN);
        asked.join().unwrap();
        assert!(page.says(i18n::t_dyn(says)), "{status} is not {says}: {:?}", page.state.market.coin_check.told);
    }
    page.check("http://127.0.0.1:9", COIN);
    assert!(page.says(t("coin_check.unreachable")));
}

/// Somebody who pasted the address of an account that holds a coin gets to the coin by one press.
#[test]
fn an_account_leads_to_the_coin_it_holds() {
    let mut page = Page::open();
    let mut report = saved();
    report.instead = Some(COIN.into());
    page.state.market.coin_check.told = Some(Ok(report));
    page.state.market.coin_check.address = "So11111111111111111111111111111111111111112".into();
    let (at, asked) = server("200 OK", format!("{{\"result\":{SAVED}}}"));
    page.state.servers.server_url = at;
    page.press(t("coin_check.check_that"));
    assert_eq!(page.state.market.coin_check.address, COIN);
    assert!(asked.join().unwrap().contains(COIN));
}
