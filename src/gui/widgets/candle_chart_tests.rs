//! The chart of a price, drawn without a window over the made-up price and the worked examples both apps are held to.

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;

const SHARED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/candles-v1.json"));
const END: i64 = 1_798_761_600;

struct Drawn {
    ctx: egui::Context,
    theme: Theme,
    look: Look,
    series: Series,
    width: f32,
    asked: bool,
}

impl Drawn {
    fn of(series: Series, width: f32) -> Drawn {
        let (ctx, theme) = (crate::gui::headless::context(), crate::gui::theme::load_theme());
        crate::gui::install_fonts(&ctx);
        theme.apply_to_egui(&ctx);
        Drawn { ctx, theme, look: Look::default(), series, width, asked: false }
    }

    /// The made-up price of ten days of hours.
    fn made_up(width: f32) -> Drawn {
        Drawn::of(candles::made_up(3_600, 240, END), width)
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> Vec<egui::epaint::ClippedShape> {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(self.width, 900.0))), events, ..Default::default() };
        let Drawn { ctx, theme, look, series, asked, .. } = self;
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                let chart = Chart { label: "A made-up price", series: Ok(&*series), age: 864_000, coins: 1_000.0, money: &|n| format!("${n}"), offset: &|_| 0 };
                *asked |= show(ui, theme, "test", look, &chart);
            }));
        })
        .shapes
    }

    fn settled(&mut self) -> Vec<egui::epaint::ClippedShape> {
        self.frame(vec![]);
        self.frame(vec![])
    }

    fn says(&mut self, words: &str) -> bool {
        find_text_in_shapes(&self.settled(), words).is_some()
    }

    fn place(&mut self, words: &str) -> Rect {
        find_text_in_shapes(&self.settled(), words).unwrap_or_else(|| panic!("no {words:?}")).rect
    }

    fn button(at: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }
    }

    fn press(&mut self, words: &str) {
        let at = self.place(words).center();
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.frame(vec![Self::button(at, true)]);
        self.frame(vec![Self::button(at, false)]);
    }

    /// Words that do not stand whole between the edges. `find_text_in_shapes` would tell only the part that does.
    fn past_the_edge(&mut self) -> Vec<String> {
        fn walk(shape: &egui::Shape, width: f32, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => {
                    let rect = text.galley.rect.translate(text.pos.to_vec2());
                    if rect.min.x < 0.0 || rect.max.x > width {
                        out.push(text.galley.text().to_string());
                    }
                }
                egui::Shape::Vec(all) => all.iter().for_each(|s| walk(s, width, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        self.settled().iter().for_each(|s| walk(&s.shape, self.width, &mut out));
        out
    }

    /// A place over the prices, `part` of the way across.
    fn over(&mut self, part: f32) -> Pos2 {
        let traded = self.place(t("chart.traded"));
        Pos2::new(traded.min.x + (self.width - traded.min.x - 20.0) * part, traded.min.y - 60.0)
    }

    fn view(&self) -> View {
        self.look.view.expect("a view")
    }
}

/// A stretch and a length of time in words, by the reader's own clock. Red with the days counted by UTC.
#[test]
fn a_stretch_is_told_by_the_readers_clock() {
    let utc: &dyn Fn(i64) -> i64 = &|_| 0;
    let west: &dyn Fn(i64) -> i64 = &|_| -8 * 3_600;
    for (from, to, here, words) in [
        (END, END + 3_600, utc, "1 January 2027, 00:00 to 01:00"),
        (END - 3_600, END, utc, "31 December 2026, 23:00 to 00:00"),
        (END, END + DAY, utc, "1 January 2027"),
        (END, END + 2 * DAY, utc, "1 January 2027 to 2 January 2027"),
        (END, END + 3_600, west, "31 December 2026, 16:00 to 17:00"),
        (END, END + DAY, west, "31 December 2026, 16:00 to 1 January 2027, 16:00"),
    ] {
        assert_eq!(stretch_words(from, to, here), words);
    }
    for (seconds, words) in [(300, "5 minutes"), (3_600, "1 hour"), (14_400, "4 hours"), (DAY, "1 day"), (2 * DAY, "2 days")] {
        assert_eq!(long_words(seconds), words);
    }
}

/// On a computer and on a phone: everything there, nothing past the edge. Red with the signs and their words in one row that
/// does not wrap.
#[test]
fn the_chart_shows_its_signs_and_its_words_at_both_widths() {
    for width in [1_280.0, 390.0] {
        let mut chart = Drawn::made_up(width);
        for words in ["chart.candles", "chart.line", "chart.one", "chart.all", "chart.last_7d", "chart.step", "chart.key_up", "chart.key_down", "chart.key_unknown", "chart.key_last", "chart.traded", "chart.closer"] {
            assert!(chart.says(t_dyn(words)), "{width}: {words}");
        }
        assert_eq!(chart.past_the_edge(), [""; 0], "{width}");
        assert!(chart.says("31 December 2026, "), "the newest candle in words");
        let wide = t("chart.wide").split("{{").next().unwrap();
        assert!(chart.says(wide), "{width}: 240 hours do not fit one by one, and the chart says what it draws instead");
        chart.press(t("chart.line"));
        assert!(!chart.says(t("chart.key_up")), "a line has no hollow candles");
    }
}

/// Pointing reads that moment: a candle, a stretch nobody traded in, one price looked up, and one nothing is known of.
/// Red with the newest candle told wherever the mouse is.
#[test]
fn pointing_reads_what_is_known_of_that_moment() {
    let shared: serde_json::Value = serde_json::from_str(SHARED).expect("the examples read");
    let series: Series = serde_json::from_value(shared["series"].clone()).expect("a series");
    let mut chart = Drawn::of(series, 1_280.0);
    let (from, to) = (7_200.0, 79_200.0);
    // Where the prices begin and end, found by going over them.
    let y = chart.over(0.5).y;
    let (mut left, mut right) = (None, None);
    for x in (0..1_280).step_by(4) {
        chart.frame(vec![egui::Event::PointerMoved(Pos2::new(x as f32, y))]);
        if chart.look.pointed.is_some() {
            left.get_or_insert(x as f32);
            right = Some(x as f32);
        }
    }
    let (left, right) = (left.expect("its left edge"), right.expect("its right edge"));
    for (moment, words) in [
        (37_800.0, format!("{} $3", t("chart.most"))),
        (45_000.0, tf("chart.quiet", &[("price", &"$2")])),
        (23_000.0, t("chart.looked_up").to_string()),
        (65_000.0, t("chart.nothing").to_string()),
    ] {
        let x = left + (right - left) * ((moment - from) / (to - from)) as f32;
        chart.frame(vec![egui::Event::PointerMoved(Pos2::new(x, y))]);
        assert!(chart.says(&words), "{moment}: no {words:?}, pointed at {:?}", chart.look.pointed);
    }
}

/// Closer shows less, further more, whole all of it, and a drag goes back in time, never past what there is.
/// Red with a drag to the right that goes forward.
#[test]
fn the_time_is_gone_through_by_buttons_and_by_dragging() {
    let mut chart = Drawn::made_up(1_280.0);
    chart.settled();
    let all = chart.view();
    chart.press(t("chart.closer"));
    chart.press(t("chart.closer"));
    let close = chart.view();
    assert!((close.to - close.from) * 3.9 < all.to - all.from && close.to == all.to, "{close:?} of {all:?}");

    let at = chart.over(0.3);
    chart.frame(vec![egui::Event::PointerMoved(at)]);
    chart.frame(vec![Drawn::button(at, true)]);
    for step in 1..=10 {
        chart.frame(vec![egui::Event::PointerMoved(at + Vec2::new(30.0 * step as f32, 0.0))]);
    }
    chart.frame(vec![Drawn::button(at + Vec2::new(300.0, 0.0), false)]);
    let gone = chart.view();
    assert!(gone.to < close.to - 3_600.0 && ((gone.to - gone.from) - (close.to - close.from)).abs() < 1.0, "{gone:?} after {close:?}");

    chart.press(t("chart.whole"));
    assert_eq!(chart.view(), all);
}

/// Another stretch or step is asked for, and the place somebody went to is let go; a newer answer for the same one keeps it.
/// Red with the chart left where it was when a newer price came.
#[test]
fn another_stretch_is_asked_for_and_a_newer_answer_keeps_the_place() {
    let mut chart = Drawn::made_up(1_280.0);
    chart.settled();
    assert!(!chart.asked);
    assert_eq!(chart.look.wants(864_000), (RANGES[1], 3_600));
    chart.press(t("chart.last_30d"));
    assert!(chart.asked && chart.look.range == RANGES[2]);

    chart.press(t("chart.closer"));
    let before = chart.view();
    chart.series = candles::made_up(3_600, 241, END + 3_600);
    chart.settled();
    let after = chart.view();
    assert_eq!((after.to - before.to, after.to - after.from), (3_600.0, before.to - before.from), "at the newest price it goes on with it");
}

/// A finger that goes up or down is the page's, one that goes sideways the chart's. Red with every drag kept by the chart.
#[test]
fn a_finger_going_up_leaves_the_chart_alone() {
    for (by, kept) in [(Vec2::new(0.0, -12.0), false), (Vec2::new(12.0, 0.0), true)] {
        let mut chart = Drawn::made_up(390.0);
        chart.settled();
        chart.press(t("chart.closer"));
        let before = chart.view();
        let at = chart.over(0.4);
        let finger = |pos, phase| egui::Event::Touch { device_id: egui::TouchDeviceId(0), id: egui::TouchId(0), phase, pos, force: None };
        chart.frame(vec![finger(at, egui::TouchPhase::Start), egui::Event::PointerMoved(at), Drawn::button(at, true)]);
        for step in 1..=6 {
            let now = at + by * step as f32;
            chart.frame(vec![finger(now, egui::TouchPhase::Move), egui::Event::PointerMoved(now)]);
        }
        assert_eq!(chart.ctx.dragged_id().is_some(), kept, "{by:?}");
        assert_eq!(chart.view() != before, kept, "{by:?}");
    }
}

/// Prices looked up one by one are dots where there is room for them, else a thin line; one that stands alone keeps its dot.
/// Red with a dot for every price.
#[test]
fn single_prices_are_dots_where_there_is_room() {
    let dots = |hours: i64| {
        let first = END - hours * 3_600;
        let prices = std::iter::once((first - 9 * 3_600, 2.0)).chain((0..hours).map(|n| (first + n * 3_600, 1.0 + (n % 5) as f64))).collect();
        let mut drawn = Drawn::of(Series { step: 3_600, prices, apart: 7_200, ..Series::default() }, 900.0);
        drawn.settled().iter().filter(|s| matches!(&s.shape, egui::Shape::Circle(c) if c.radius == 2.5)).count()
    };
    assert_eq!((dots(20), dots(140)), (21, 1));
}
