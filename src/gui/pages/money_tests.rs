//! The Money part of the Donate page (money.rs), drawn without a window. The books are the invented ones
//! of scripts/tests/fixtures/server-books-v1.json; the bars' sums are held to that file by
//! crates/humanity-protocol/src/server_books_tests.rs, so these check what the page shows of them.

use super::*;
use crate::gui::server_books::Shown;
use crate::gui::GuiState;

const SERVER: &str = "https://server.example";

pub(crate) fn sample() -> Books {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/server-books-v1.json");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    serde_json::from_value(v["books"].clone()).unwrap()
}

/// A made-up year of money coming in (docs/design/money-page.md, "Month by month"), for the charts.
pub(crate) fn sample_year() -> Books {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/income-by-month-v1.json");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    serde_json::from_value(v["books"].clone()).unwrap()
}

/// That year, published by the server this state is talking to.
pub(crate) fn show_sample_year(state: &mut GuiState) {
    let server = state.servers.server_url.clone();
    state.governance.books.show_for_test(&server, sample_year(), AT);
}

/// The day the sample was made for.
fn day() -> i64 {
    parse_date("2026-12-22").unwrap()
}

const AT: u64 = 1_797_940_800_000; // 22 December 2026

/// The sample, published by the server this state is talking to.
pub(crate) fn show_sample(state: &mut GuiState) {
    let server = state.servers.server_url.clone();
    state.governance.books.show_for_test(&server, sample(), AT);
}

/// A window that keeps its state from frame to frame, for presses and keys.
struct Window {
    ctx: egui::Context,
    theme: Theme,
    size: egui::Vec2,
    n: u32,
}

impl Window {
    fn new(width: f32) -> Window {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let mut theme = crate::gui::theme::load_theme();
        theme.ground = Default::default(); // no picture behind the page: a box is known by its fill
        theme.apply_to_egui(&ctx);
        ctx.enable_accesskit();
        Window { ctx, theme, size: egui::vec2(width, 9000.0), n: 0 }
    }

    fn frame(&mut self, events: Vec<egui::Event>, draw: &mut dyn FnMut(&egui::Context, &mut egui::Ui, &Theme)) -> egui::FullOutput {
        self.n += 1;
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)), time: Some(self.n as f64 / 10.0), events, ..Default::default() };
        let ctx = self.ctx.clone();
        let theme = self.theme.clone();
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ctx, ui, &theme)));
        })
    }

    /// The part drawn twice (the first frame lays out), then `events`, then once more.
    fn money(&mut self, b: &Books, view: &mut View, events: Vec<egui::Event>) -> egui::FullOutput {
        let p = Published { books: b.clone(), at: AT, author: "cd".repeat(32) };
        let mut draw = |_: &egui::Context, ui: &mut egui::Ui, theme: &Theme| super::draw(ui, theme, &p, day(), view);
        self.frame(Vec::new(), &mut draw);
        self.frame(events, &mut draw);
        self.frame(Vec::new(), &mut draw)
    }
}

fn found(out: &egui::FullOutput, words: &str) -> Option<egui::Rect> {
    crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).map(|f| f.rect)
}

fn press(at: egui::Pos2) -> Vec<egui::Event> {
    let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    vec![egui::Event::PointerMoved(at), button(true), button(false)]
}

fn key(key: egui::Key) -> Vec<egui::Event> {
    [true, false].map(|pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() }).into()
}

/// The Donate page of a person connected to [`SERVER`], and whether `words` are on it.
fn donate_shows(state: &mut GuiState, words: &str) -> bool {
    let mut w = Window::new(1000.0);
    let theme = w.theme.clone();
    let mut out = None;
    for _ in 0..2 {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, w.size)), ..Default::default() };
        out = Some(w.ctx.run_pass(input, |ctx| crate::gui::pages::donate::draw(ctx, &theme, state)));
        w.n += 1;
    }
    found(&out.unwrap(), words).is_some()
}

/// A SERVER THAT PUBLISHES NO BOOKS SHOWS NO MONEY PART, one that does shows it, and what a server sends
/// that this app could not check is one line and never a figure. Talking to another server takes the last
/// one's money off the page at once.
#[test]
fn the_donate_page_shows_the_money_part_only_for_books_that_were_published() {
    let mut state = GuiState::default();
    state.servers.server_url = SERVER.into();
    assert!(!donate_shows(&mut state, t("books.title")), "nothing asked yet");
    assert!(!donate_shows(&mut state, t("books.jump")));
    state.governance.books.shown = Shown::Nothing;
    assert!(!donate_shows(&mut state, t("books.title")), "a server with no books");
    state.governance.books.show_for_test(SERVER, Books::default(), AT);
    assert!(!donate_shows(&mut state, t("books.title")), "books with no book in them");
    show_sample(&mut state);
    assert!(donate_shows(&mut state, t("books.title")));
    assert!(donate_shows(&mut state, t("books.jump")), "and the button at the top that goes to it");
    assert!(donate_shows(&mut state, "Running the example server"));
    assert!(donate_shows(&mut state, "Sample Hosting"));

    state.servers.server_url = "https://another.example".into();
    assert!(!donate_shows(&mut state, "Sample Hosting"), "one server's money is never shown as another's");

    state.governance.books.shown = Shown::Refused;
    assert!(donate_shows(&mut state, t("books.page_refused")));
    assert!(!donate_shows(&mut state, t("books.title")));
}

/// The Donate page in a window of `size`, `frames` times; `click` is pressed once it has been laid out.
fn donate_frames(state: &mut GuiState, size: egui::Vec2, frames: u32, click: Option<&str>) -> egui::FullOutput {
    let mut w = Window::new(size.x);
    let theme = w.theme.clone();
    // The page's own cards, as the app loads them at its start, and one address longer than those.
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    state.governance.donate_page = crate::gui::load_donate_page(&data);
    state.governance.donate_methods = crate::gui::load_donate_methods(&data);
    assert!(!state.governance.donate_page.without_money.is_empty() && !state.governance.donate_methods.is_empty(), "the page's cards are read");
    let mut long = state.governance.donate_methods[0].clone();
    (long.network, long.value) = ("Sample".into(), "https://give.example/an-address/longer-than-a-phone/is-wide/for-this-test".into());
    state.governance.donate_methods.push(long);
    let mut out: Option<egui::FullOutput> = None;
    for n in 0..frames {
        let events = match (click, n) {
            (Some(words), 2) => press(found(out.as_ref().unwrap(), words).unwrap_or_else(|| panic!("nothing says {words}")).center()),
            _ => Vec::new(),
        };
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), time: Some(f64::from(n) / 30.0), events, ..Default::default() };
        out = Some(w.ctx.run_pass(input, |ctx| crate::gui::pages::donate::draw(ctx, &theme, state)));
        w.n += 1;
    }
    out.unwrap()
}

/// ON A PHONE THE WHOLE DONATE PAGE STAYS INSIDE THE SCREEN, the Money part with its bars open too. Drawn
/// with the page round it: alone the part fitted, and under a card wider than the phone it did not
/// (2026-12-23, seen in the picture of the page).
#[test]
fn on_a_phone_the_part_stays_inside_the_screen_with_the_page_above_it() {
    let mut state = GuiState::default();
    state.servers.server_url = SERVER.into();
    show_sample(&mut state);
    for who in ["Sample Hosting", "Sample Names"] {
        state.governance.books.view.set(&bar_key("running", Way::Out, who), Step::Payments);
    }
    state.governance.books.view.set("coin/promotions/", Step::Payments);
    let out = donate_frames(&mut state, egui::vec2(412.0, 9000.0), 3, None);
    assert!(found(&out, "The example owner's sample coin").is_some(), "the page is drawn to its end");
    for c in &out.shapes {
        let r = c.shape.visual_bounding_rect();
        assert!(!r.is_finite() || r.max.x <= 413.0, "something runs past the edge, to {}: {:?}", r.max.x, c.shape);
    }
}

/// Every card is as wide as the page however little is in it (2026-12-23: on a phone the first was narrower
/// than the rest, seen in the picture of the page).
#[test]
fn every_card_is_as_wide_as_the_page() {
    let mut b = sample();
    b.items.clear();
    b.entries.clear();
    b.holdings.clear();
    for width in [412.0, 1_000.0] {
        let mut w = Window::new(width);
        let out = w.money(&b, &mut View::default(), Vec::new());
        let cards: Vec<f32> = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Rect(r) if r.fill == w.theme.bg_card() && r.stroke.color == w.theme.border() => Some(r.rect.width()),
                _ => None,
            })
            .collect();
        assert_eq!(cards.len(), 1 + b.books.len(), "{cards:?}");
        assert!(cards.iter().all(|c| (c - cards[0]).abs() < 1.0 && *c > width - 40.0), "{width}: {cards:?}");
    }
}

/// An item's link is one line of words however much of its row the words before it take: at some of these
/// widths next to nothing is left, where a button in a scope of its own broke them letter by letter
/// (2026-12-23, seen in the picture of the page).
#[test]
fn an_items_link_is_never_broken_up() {
    for width in (300..=460).step_by(8) {
        let mut view = View::default();
        view.set(&bar_key("running", Way::Out, "Sample Names"), Step::Coming);
        let out = Window::new(width as f32).money(&sample(), &mut view, Vec::new());
        let link = found(&out, t("books.open_link")).expect("the item's link");
        assert!(link.height() < 40.0, "in a window {width} wide: {link:?}");
    }
}

/// The button at the top of the page brings the Money part to the top of the window.
#[test]
fn the_button_goes_down_to_the_part() {
    let mut state = GuiState::default();
    state.servers.server_url = SERVER.into();
    show_sample(&mut state);
    let size = egui::vec2(1000.0, 600.0);
    let before = donate_frames(&mut state, size, 3, None);
    assert!(found(&before, t("books.title")).is_none_or(|r| r.min.y > 600.0), "it starts below the window");
    let after = donate_frames(&mut state, size, 90, Some(t("books.jump")));
    let title = found(&after, t("books.title")).expect("the part's title");
    assert!(title.min.y >= 0.0 && title.min.y < 120.0, "at the top: {title:?}");
}

/// NOW is the regular items of the books that count, and the sentence compares the two; the other books'
/// money is in neither.
#[test]
fn now_is_an_ordinary_month_of_the_books_that_count() {
    let b = sample();
    let (comes_in, goes_out) = ordinary_month(&b);
    let stall = b.items.iter().find(|i| i.id == "i-stall").unwrap().cents();
    assert!(comes_in < stall, "the sample's other book is larger than all of the server's income, so it would show");
    let out = Window::new(1000.0).money(&b, &mut View::default(), Vec::new());
    assert!(found(&out, &compare_words(comes_in, goes_out)).is_some());
    assert!(found(&out, &dollars(comes_in)).is_some() && found(&out, &dollars(goes_out)).is_some());

    let mut none = b.clone();
    none.books.iter_mut().for_each(|k| k.counts_for_server = false);
    let out = Window::new(1000.0).money(&none, &mut View::default(), Vec::new());
    assert!(found(&out, t("books.now")).is_none(), "no book that counts, so nothing to compare");
}

/// The sentence in each of its cases. It says what is not covered and never who pays it.
#[test]
fn the_sentence_that_compares() {
    assert_eq!(compare_words(0, 0), t("books.compare_none"));
    assert_eq!(compare_words(500, 0), "In an ordinary month $5 comes in, and no regular cost is written down.");
    assert_eq!(compare_words(0, 500), "In an ordinary month it costs $5, and nothing comes in regularly.");
    assert_eq!(compare_words(500, 500), "In an ordinary month, the $5 that comes in covers all of the $5 it costs.");
    assert_eq!(compare_words(150, 1_000), "In an ordinary month, $1.50 comes in toward the $10 it costs, so $8.50 is not covered.");
}

/// What a bar's length says is said in words too, and a sliver is never "0%".
#[test]
fn a_share_in_words() {
    assert_eq!(share_words(0, true, Way::Out), "0% of all costs so far");
    assert_eq!(share_words(1, true, Way::Out), "Under 1% of all costs so far");
    assert_eq!(share_words(2_450, true, Way::In), "25% of all income so far");
    assert_eq!(share_words(9_999, false, Way::Out), "Over 99% of the costs in an ordinary month");
    assert_eq!(share_words(10_000, false, Way::In), "100% of the income in an ordinary month");
}

/// THE BAR OPENS IN STEPS: closed, it is the name, the month, the total and the share; a press shows what
/// is coming up; "All payments" shows every one of them, by month, with the corrected line marked; a
/// press on the bar closes it all again.
#[test]
fn a_bar_opens_in_steps() {
    let b = sample();
    let g = group(&b, "running", Way::Out, day());
    let x = g.bars.iter().find(|x| x.who == "Sample Hosting").unwrap();
    let mut view = View::default();
    let mut w = Window::new(1000.0);
    let out = w.money(&b, &mut view, Vec::new());
    let name = found(&out, "Sample Hosting").expect("the bar");
    assert!(found(&out, &sums_words(x.month, x.total, true)).is_some(), "its month and its total");
    assert!(found(&out, &share_words(x.share, g.by_total, Way::Out)).is_some(), "its share, in words");
    assert!(found(&out, "next due 1 January 2027").is_none() && found(&out, t("books.coming")).is_none(), "closed");

    let out = w.money(&b, &mut view, press(name.center()));
    assert_eq!(view.step(&bar_key("running", Way::Out, "Sample Hosting")), Step::Coming);
    assert!(found(&out, "next due 1 January 2027").is_some());
    assert!(found(&out, "19.25 EUR a month (about $22.31)").is_some());
    assert!(found(&out, "ended 14 June 2026").is_some(), "the old price is still there");
    assert!(found(&out, "June 2026:").is_none(), "no payment yet");
    let all = found(&out, "All payments (4)").expect("the next step");

    let out = w.money(&b, &mut view, press(all.center()));
    for words in ["July 2026: $22.60", "June 2026: $17", "19.25 EUR (worth $22.60 that day)", "The first line had a zero too many.", "Corrected on 3 June 2026"] {
        assert!(found(&out, words).is_some(), "{words}");
    }
    assert!(found(&out, "$170").is_some(), "the corrected line is still there");
    let (july, june) = (found(&out, "July 2026").unwrap(), found(&out, "June 2026:").unwrap());
    assert!(july.min.y < june.min.y, "newest first");

    let out = w.money(&b, &mut view, press(name.center()));
    assert!(found(&out, t("books.coming")).is_none() && found(&out, "July 2026").is_none(), "closed again");
}

/// By keyboard: Tab reaches a bar, Enter opens it, and a screen reader is told its name, its numbers and
/// whether it is open.
#[test]
fn a_bar_is_a_button_to_the_keyboard_and_to_a_screen_reader() {
    let b = sample();
    let mut view = View::default();
    let mut w = Window::new(1000.0);
    let node = |out: &egui::FullOutput| {
        let update = out.platform_output.accesskit_update.as_ref().expect("a screen reader's tree");
        update.nodes.iter().map(|(_, n)| n.clone()).find(|n| n.label().is_some_and(|l| l.starts_with("Sample Parts."))).expect("the bar is in it")
    };
    let out = w.money(&b, &mut view, Vec::new());
    let n = node(&out);
    assert!(n.label().unwrap().contains("$61.07 so far"), "{:?}", n.label());
    assert_eq!(n.is_expanded(), Some(false));
    for _ in 0..40 {
        w.money(&b, &mut view, key(egui::Key::Tab));
        w.money(&b, &mut view, key(egui::Key::Enter));
        if view.step(&bar_key("running", Way::Out, "Sample Parts")) == Step::Coming {
            break;
        }
    }
    assert_eq!(view.step(&bar_key("running", Way::Out, "Sample Parts")), Step::Coming, "Tab and Enter opened it");
    let out = w.money(&b, &mut view, Vec::new());
    assert_eq!(node(&out).is_expanded(), Some(true));
}

/// MONEY THAT CAME IN SAYS WHAT KIND IT IS, on the bar and to a screen reader; open, one sentence says what
/// each kind means, and with two of them each line says its own. A kind this app has no words for is
/// another kind of income, never its bare id. A cost has none.
#[test]
fn money_that_came_in_says_what_kind_it_is() {
    let mut b = sample();
    b.items.iter_mut().find(|i| i.id == "i-video-in").unwrap().kind = "raffle".into();
    let (tips, ads, commission, other, unknown) = (kind_words("tips").0, kind_words("ads").0, kind_words("commission").0, kind_words("other").0, t("books.kind_unknown"));
    let mut view = View::default();
    let mut w = Window::new(412.0);
    let out = w.money(&b, &mut view, Vec::new());
    let at = |out: &egui::FullOutput, words: &str| widgets::tint_section::texts_at(out, words);
    assert_eq!((at(&out, tips).len(), at(&out, ads).len(), at(&out, unknown).len()), (1, 0, 1));
    assert_eq!(at(&out, &format!("{commission} and {other}")).len(), 1, "both kinds of the prints");
    assert_eq!(at(&out, commission).len(), 1, "the coin's fee, in its own part");
    assert!(at(&out, commission)[0].min.y > found(&out, "The example owner's sample coin").unwrap().min.y);
    assert!(found(&out, "raffle").is_none());
    let update = out.platform_output.accesskit_update.as_ref().unwrap();
    let label = |who: &str, side: &str| update.nodes.iter().filter_map(|(_, n)| n.label()).any(|l| l.starts_with(who) && l.contains(side));
    assert!(label(&format!("Sample Tips. {tips}. "), "") && label("Sample Video. $", "costs"), "said to a screen reader, and only of income");

    // Its bar, which is under the chart that names the same lines.
    let bar = |out: &egui::FullOutput, who: &str| at(out, who).last().unwrap().center();
    let out = w.money(&b, &mut view, press(bar(&out, "Sample Gallery")));
    assert!(found(&out, t("books.kind_commission_what")).is_some() && found(&out, t("books.kind_other_what")).is_some());
    let out = w.money(&b, &mut view, press(found(&out, "All payments (2)").unwrap().center()));
    assert_eq!((at(&out, commission).len(), at(&out, other).len()), (2, 2), "each payment says its own, besides the coin's bar and the stall's");
    let out = w.money(&b, &mut view, press(bar(&out, "Sample Tips")));
    let out = w.money(&b, &mut view, press(found(&out, "All payments (2)").unwrap().center()));
    assert_eq!(at(&out, tips).len(), 1, "one kind is said once, on the bar");
    assert!(found(&out, t("books.kind_tips_what")).is_some());
    let out = w.money(&b, &mut view, press(bar(&out, "Sample Launchpad")));
    assert_eq!(at(&out, t("books.kind_commission_what")).len(), 2, "in the coin's part too");

    // Two kinds of regular income under one name: each of them says its own as well.
    let mut b = sample();
    b.items.iter_mut().find(|i| i.id == "i-video-in").unwrap().paid_to_or_by = "Sample Tips".into();
    let mut view = View::default();
    view.set(&bar_key("running", Way::In, "Sample Tips"), Step::Coming);
    let out = Window::new(412.0).money(&b, &mut view, Vec::new());
    assert_eq!((at(&out, tips).len(), at(&out, ads).len()), (1, 1));
}

/// EVERY KIND AN OWNER CAN CHOOSE HAS ITS NAME AND ITS SENTENCE, so a new id in the file without its words
/// is seen here and not on somebody's page.
#[test]
fn every_kind_of_income_has_its_words() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/donate/income_kinds.json");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let kinds: Vec<&str> = v["kinds"].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
    assert!(["tips", "ads", "commission", "other"].iter().all(|k| kinds.contains(k)), "{kinds:?}");
    for k in kinds {
        let (name, what) = kind_words(k);
        assert!(name != t("books.kind_unknown") && i18n::has(&what), "{k} has no words");
    }
}

/// A book's note is at its full size above its first figure, and the server's own books come before the
/// others whatever order they were written in.
#[test]
fn a_note_is_above_every_figure_and_the_servers_books_come_first() {
    let mut b = sample();
    b.books.reverse();
    let out = Window::new(1000.0).money(&b, &mut View::default(), Vec::new());
    let y = |words: &str| found(&out, words).unwrap_or_else(|| panic!("{words}")).min.y;
    assert!(y("Running the example server") < y("The example owner's sample prints"));
    assert!(y("Running the example server") < y("The example owner's garden stall"));
    assert!(y("A separate thing the owner does.") < y("Sample Market"));
    assert!(y("A sample note.") < y("Sample Gallery"));
    let size = |words: &str| found(&out, words).unwrap().height();
    assert!(size("A separate thing the owner does.") >= size("Sample Market"), "never in the small print");
}

/// One company that is paid and pays has a bar on each side, never one netted off.
#[test]
fn a_name_on_both_sides_has_two_bars() {
    let out = Window::new(1000.0).money(&sample(), &mut View::default(), Vec::new());
    assert_eq!(widgets::tint_section::texts_at(&out, "Sample Video").len(), 2);
}

/// A holding says the day it was true, and one more than a month old with no newer one says it has not
/// been updated.
#[test]
fn a_holding_says_its_day_and_when_it_is_old() {
    let mut b = sample();
    let out = Window::new(1000.0).money(&b, &mut View::default(), Vec::new());
    assert!(found(&out, "1,200,000 Prints in the store, on 1 December 2026").is_some());
    assert!(found(&out, "days ago").is_none(), "the August one was updated in December");
    b.holdings.retain(|h| h.id != "h-2");
    let out = Window::new(1000.0).money(&b, &mut View::default(), Vec::new());
    assert!(found(&out, "126 days ago").is_some());
}

/// THE COIN'S PART IS APART: last on the page whatever order it was written in, its note above its first
/// figure in the reader's language, a line saying none of it is the server's, and not one dollar sum or
/// share worked out from it. Its paid promotions are one bar: closed, what was paid and how many; open,
/// each one, whom it was paid to, and whether the post says so.
#[test]
fn a_coins_part_is_apart_and_lists_its_paid_promotions() {
    let mut b = sample();
    b.books.reverse();
    let mut view = View::default();
    let mut w = Window::new(1000.0);
    let out = w.money(&b, &mut view, Vec::new());
    let y = |out: &egui::FullOutput, words: &str| found(out, words).unwrap_or_else(|| panic!("{words}")).min.y;
    let title = y(&out, "The example owner's sample coin");
    for before in ["The example owner's sample prints", "The example owner's garden stall", "Running the example server"] {
        assert!(y(&out, before) < title, "{before}");
    }
    let bar = y(&out, t("books.promotions"));
    // One note of two paragraphs, drawn whole.
    let note = &b.books[0].note;
    assert!(note.contains("\n\n") && title < y(&out, note) && y(&out, note) < y(&out, t("books.coin_apart")));
    assert!(y(&out, t("books.coin_apart")) - found(&out, note).unwrap().max.y > 12.0, "the page's own words are a paragraph of their own");
    assert!(y(&out, t("books.coin_apart")) < y(&out, "Sample Launchpad") && y(&out, "Sample Launchpad") < bar);
    assert!(found(&out, "0.2 SOL and $30 paid in all. Promotions: 2").is_some());
    assert!(found(&out, "150,000 SMPL for 0.4 SOL. Purchases: 1").is_some() && found(&out, "100,000.5 SMPL for 0.3 SOL. Sales: 1").is_some());
    assert!(found(&out, "Sample Channel").is_none(), "closed");
    assert!(found(&out, "$75").is_none(), "nothing adds the promotions to the other costs");

    let at = found(&out, t("books.promotions")).unwrap().center();
    let out = w.money(&b, &mut view, press(at));
    for words in ["Sample Channel", "A pinned post", "0.2 SOL", "Sample Group", "October 2026: 0.2 SOL and $30", "Corrected on 1 November 2026", t("books.post_says_paid"), t("books.post_not_said"), t("books.open_post"), t("books.promotions_note")] {
        assert!(found(&out, words).is_some(), "{words}");
    }
    let out = w.money(&b, &mut view, press(at));
    assert!(found(&out, "Sample Channel").is_none(), "and closed again");
}

/// THE LARGEST BOOKS A SERVER MAY SEND ARE STILL A PAGE: bars and payments arrive in pieces, at a wide
/// window and a phone's, and nothing runs past the edge.
#[test]
fn the_largest_books_arrive_in_pieces() {
    use humanity_protocol::server_books::{ENTRIES_MAX, WHO_MAX};
    let mut b = sample();
    let line = b.entries[5].clone();
    b.entries = (0..ENTRIES_MAX)
        .map(|n| Entry { id: format!("e-{n}"), paid_to_or_by: if n < 1_000 { "Sample Parts".into() } else { format!("{n} {}", "W".repeat(WHO_MAX - 5)) }, ..line.clone() })
        .collect();
    for width in [1_000.0, 412.0] {
        let mut view = View::default();
        view.set(&bar_key("running", Way::Out, "Sample Parts"), Step::Payments);
        let mut w = Window::new(width);
        let out = w.money(&b, &mut view, Vec::new());
        let payments = widgets::tint_section::texts_at(&out, "A spare disk").len();
        assert_eq!(payments, PAYMENTS_AT_A_TIME, "the first piece of the payments");
        let more = found(&out, &tf("books.more", &[("count", &(1_000 - PAYMENTS_AT_A_TIME))])).expect("and a way to the rest");
        assert!(found(&out, "costs so far").is_some());
        for c in &out.shapes {
            let r = c.shape.visual_bounding_rect();
            assert!(!r.is_finite() || r.max.x <= width + 1.0, "{width}: something runs past the edge, to {}", r.max.x);
        }
        let out = w.money(&b, &mut view, press(more.center()));
        assert_eq!(widgets::tint_section::texts_at(&out, "A spare disk").len(), 2 * PAYMENTS_AT_A_TIME);
    }
}

/// WHAT CAME IN, MONTH BY MONTH: a chart in each book that had more than one month of it, each line named at its
/// end, the figures in a table once it is asked for, and the coin's chart under its own notice in its own
/// currency, on a computer and on a phone.
#[test]
fn what_came_in_is_drawn_month_by_month_and_written_in_a_table() {
    let b = sample_year();
    for width in [1000.0, 412.0] {
        let (mut w, mut view) = (Window::new(width), View::default());
        let out = w.money(&b, &mut view, Vec::new());
        let at = |out: &egui::FullOutput, words: &str| found(out, words).unwrap_or_else(|| panic!("nothing says {words} at {width}"));
        let coin = tf("books.chart_coin", &[("kinds", &t("books.kind_commission")), ("currency", &"SOL")]);
        assert!(at(&out, t("books.chart_dollars")).top() < at(&out, "Nothing is promised about the coin.").top());
        assert!(at(&out, "Nothing is promised about the coin.").bottom() < at(&out, &coin).top(), "the notice stands above the coin's first figure");
        let one_month = tf("books.chart_coin", &[("kinds", &t("books.kind_commission")), ("currency", &"USD")]);
        assert!(found(&out, &one_month).is_none(), "one month is no chart");
        for words in ["Example pledges", "Example shop", "Example videos", "Example launchpad", t("books.chart_gap"), "$50", "2 SOL", "Dec 2026, so far"] {
            let r = at(&out, words);
            assert!(r.left() >= 0.0 && r.right() <= width, "{words} is at {r:?} in a window {width} wide");
        }

        assert!(found(&out, t("books.chart_together")).is_none(), "no table until it is asked for");
        let out = w.money(&b, &mut view, press(at(&out, t("books.chart_numbers")).center()));
        for words in [t("books.chart_together"), "December 2026, so far", "$106.45"] {
            at(&out, words);
        }
        at(&out, t("books.chart_hide"));
    }
}

/// A month pointed at says every line's figure, and says so when nobody wrote anything down.
#[test]
fn a_month_pointed_at_says_every_line() {
    let b = sample_year();
    let c = &humanity_protocol::server_books::income_by_month(&b, "town", day())[0];
    let want = ["December 2026, so far", "Example pledges: $46", "Example tips: $12", &format!("Example videos: {}", t("books.chart_nothing")), "Example shop: $21.50"].join("\n");
    assert_eq!(months::told(c, 11), want);
    assert_eq!(months::month_so_far(c, 9, true), "Oct 2026");
}
