//! A price over time that a person can look into: candles or a line, what was traded under it, closer and further, and every
//! candle read out in words (2027-01-01, docs/design/price-chart.md). The operator, that day: "Can we show a chart? Can we add
//! the chart? People really seem to like the candles and stuff."
//!
//! WHAT IT TELLS APART. A stretch of which every trade was read has candles, and a place without one is where nobody traded.
//! For the time before there may be single prices, looked up one by one: dots with a thin line, never candles, because the
//! highest and the lowest between them are not known. Of everything else nothing is known, and it is hatched and says so; no
//! line is ever drawn across it. The sums are `humanity_protocol::candles`.
//!
//! ONE PLAIN COLOR. Red and green would say that one way is good. A candle that ended higher than it began is hollow, one
//! that ended lower is filled, and the words under the chart say which is which.
//!
//! NO CANDLE TOO NARROW TO READ. Where there are more than fit, neighbors are drawn as one, and the chart says how much
//! time each of them stands for.
//!
//! A mouse reads the candle it is over, a finger the one it taps; either drags the time along. A finger that goes up or down
//! scrolls the page as everywhere. Closer and Further are buttons too, and the control key with the wheel, and two fingers.
//!
//! The website's twin is web/shared/candle-chart.js: the same choices, the same places, the same words.

use egui::{Align2, Color32, FontId, Key, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn, tf, tn};
use humanity_protocol::candles::{self, At, Candle, Mark, Series, View, RANGES, STEPS};

use super::view_toggle::{self, Choice, Picture};
use super::{Button, Hint};
use crate::gui::theme::Theme;

const DAY: i64 = 86_400;
/// The least width that tells a hollow candle from a filled one.
const LEAST: f64 = 6.0;
/// How far apart dots are told from a thick line.
const DOTS: f32 = 8.0;
/// The closest look: so many candles across.
const CLOSEST: f64 = 8.0;

/// What a person chose to look at, kept by the page that shows the chart.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    /// How many seconds back, 0 for everything ([`RANGES`]).
    pub range: i64,
    /// How long a candle stands for, 0 until one fits the range.
    pub step: i64,
    line: bool,
    all: bool,
    view: Option<View>,
    /// All there was at the last drawing, to go on with the newest price when more comes.
    whole: Option<View>,
    pointed: Option<i64>,
    /// The mouse put it there.
    over: bool,
    /// Where a drag began: the place, the view then, and whose it is.
    drag: Option<(Pos2, View, Whose)>,
}

/// Whose a drag is, until the finger or the button is let go.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Whose {
    /// It has not gone far enough to tell.
    Open,
    Chart,
    /// A finger that went up or down: the page is scrolled by it.
    Page,
}

impl Default for Look {
    fn default() -> Self {
        Self { range: RANGES[1], step: 0, line: false, all: false, view: None, whole: None, pointed: None, over: false, drag: None }
    }
}

impl Look {
    /// The stretch and the step to ask for, where something is known for `age` seconds back.
    pub fn wants(&self, age: i64) -> (i64, i64) {
        (self.range, if self.step == 0 { candles::fitting(self.range, age) } else { self.step })
    }

    fn start_anew(&mut self) {
        *self = Self { range: self.range, step: self.step, line: self.line, all: self.all, ..Self::default() };
    }

    /// Somebody who stands at the newest price goes on with it; everybody else stays where they are.
    fn follow(&mut self, whole: View) -> View {
        let view = match (self.view, self.whole) {
            (Some(v), Some(before)) if v.from > before.from || v.to < before.to => v.moved(if v.to >= before.to { whole.to - before.to } else { 0.0 }, whole),
            _ => whole,
        };
        (self.view, self.whole) = (Some(view), Some(whole));
        view
    }
}

/// What the chart is drawn from.
pub struct Chart<'a> {
    /// What it is of, for a screen reader.
    pub label: &'a str,
    /// The prices, or why there are none yet.
    pub series: Result<&'a Series, &'a str>,
    /// For how many seconds back anything is known, whatever the stretch shown.
    pub age: i64,
    /// How many there are, which offers the value of them all; 0 for no such choice.
    pub coins: f64,
    /// An amount in words: "$0.0000591" from "0.0000591".
    pub money: &'a dyn Fn(&str) -> String,
    /// How many seconds the reader's clock is ahead of UTC at a moment.
    pub offset: &'a dyn Fn(i64) -> i64,
}

/// Draw it, as wide as there is room. True when another stretch or step is wanted ([`Look::wants`]).
pub fn show(ui: &mut Ui, theme: &Theme, id: &str, look: &mut Look, chart: &Chart) -> bool {
    let asks = choices(ui, theme, id, look, chart);
    let series = match chart.series {
        Ok(s) if s.sound() => s,
        Ok(_) => {
            small(ui, theme, t("chart.no_answer"));
            return asks;
        }
        Err(why) => {
            small(ui, theme, why);
            return asks;
        }
    };
    let Some((from, to)) = series.whole() else {
        small(ui, theme, t("chart.empty"));
        return asks;
    };
    let whole = View { from: from as f64, to: to as f64 };
    let view = look.follow(whole);
    let (valued, by) = (look.all && chart.coins > 0.0, chart.coins);
    let wide = f64::from((ui.available_width() - 70.0).max(1.0)) * series.step as f64 / (view.to - view.from);
    let step = candles::drawn_step(series.step, wide, LEAST);
    let drawn = if valued { series.times(by).gathered(step) } else { series.gathered(step) };
    tell(ui, theme, look, chart, &drawn, whole);
    plot(ui, theme, id, look, chart, &drawn, whole, series.step as f64 * CLOSEST);
    foot(ui, theme, look, &drawn, whole, series.step);
    asks
}

fn small(ui: &mut Ui, theme: &Theme, words: &str) {
    ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
}

// ── The words ───────────────────────────────────────────────────────────────────────────────────

fn clock(local: i64) -> String {
    let s = local.rem_euclid(DAY);
    format!("{:02}:{:02}", s / 3_600, s % 3_600 / 60)
}

fn day(local: i64) -> String {
    crate::net::household::date_words(local.max(0) as u64)
}

/// A day and a time by the reader's clock.
pub fn moment_words(moment: i64, offset: &dyn Fn(i64) -> i64) -> String {
    let local = moment + offset(moment);
    tf("chart.day_time", &[("day", &day(local)), ("time", &clock(local))])
}

/// What stands under a mark of the time.
fn mark_words(local: i64, mark: Mark) -> String {
    let (year, month, day) = humanity_core::civil_date::epoch_days_to_ymd(local.div_euclid(DAY));
    let short = || t_dyn(&format!("calendar.month_short_{month}"));
    match mark {
        Mark::Clock => clock(local),
        Mark::Day => tf("calendar.date_short", &[("month", &short()), ("day", &day)]),
        Mark::Month => short().to_string(),
        Mark::Year => year.to_string(),
    }
}

/// A stretch of time by the reader's clock: "1 January 2027, 14:00 to 15:00", or only its days where it is made of whole ones.
pub fn stretch_words(from: i64, to: i64, offset: &dyn Fn(i64) -> i64) -> String {
    let (a, b) = (from + offset(from), to + offset(to));
    let starts = |local: i64| local.rem_euclid(DAY) == 0;
    let same = |x: i64, y: i64| x.div_euclid(DAY) == y.div_euclid(DAY);
    if starts(a) && starts(b) {
        return if same(a, b - 1) { day(a) } else { tf("chart.from_to", &[("from", &day(a)), ("to", &day(b - 1))]) };
    }
    let end = if same(a, b) || (starts(b) && same(a, b - 1)) { clock(b) } else { moment_words(to, offset) };
    tf("chart.from_to", &[("from", &moment_words(from, offset)), ("to", &end)])
}

/// A length of time: "5 minutes", "4 hours", "2 days".
pub fn long_words(seconds: i64) -> String {
    if seconds % DAY == 0 {
        tn("chart.days", seconds / DAY, &[])
    } else if seconds % 3_600 == 0 {
        tn("chart.hours", seconds / 3_600, &[])
    } else {
        tn("chart.minutes", seconds / 60, &[])
    }
}

// ── The choices over it ─────────────────────────────────────────────────────────────────────────

fn word<'a>(word: &'a str, hint: &'a str) -> Choice<'a> {
    Choice { word, hint, picture: Picture::None }
}

fn choices(ui: &mut Ui, theme: &Theme, id: &str, look: &mut Look, chart: &Chart) -> bool {
    let mut asks = false;
    ui.horizontal_wrapped(|ui| {
        let mut kind = usize::from(look.line);
        view_toggle::show_choices(ui, theme, (id, "kind"), &[word(t("chart.candles"), "chart.candles_hint"), word(t("chart.line"), "chart.line_hint")], &mut kind);
        look.line = kind == 1;
        if chart.coins > 0.0 {
            let mut of = usize::from(look.all);
            view_toggle::show_choices(ui, theme, (id, "of"), &[word(t("chart.one"), "chart.one_hint"), word(t("chart.all"), "chart.all_hint")], &mut of);
            look.all = of == 1;
        }
        let ranges = RANGES.map(|r| word(t_dyn(&format!("chart.last_{}d", r / DAY)), if r == 0 { "chart.range_all_hint" } else { "chart.range_hint" }));
        let mut range = RANGES.iter().position(|r| *r == look.range).unwrap_or(1);
        if view_toggle::show_choices(ui, theme, (id, "range"), &ranges, &mut range) {
            (look.range, look.step) = (RANGES[range], 0);
            look.start_anew();
            asks = true;
        }
    });
    let steps: Vec<i64> = STEPS.iter().copied().filter(|s| candles::offered(*s, look.range, chart.age)).collect();
    if steps.len() > 1 {
        let words: Vec<String> = steps.iter().map(|s| long_words(*s)).collect();
        let offered: Vec<Choice> = words.iter().map(|w| word(w, "chart.step_hint")).collect();
        // Until somebody chooses one, the step of what came.
        let now = if look.step == 0 { chart.series.ok().map_or(look.wants(chart.age).1, |s| s.step) } else { look.step };
        let mut step = steps.iter().position(|s| *s == now).unwrap_or(0);
        ui.horizontal(|ui| {
            small(ui, theme, t("chart.step"));
            if view_toggle::show_choices(ui, theme, (id, "step"), &offered, &mut step) {
                look.step = steps[step];
                look.start_anew();
                asks = true;
            }
        });
    }
    asks
}

// ── One candle in words ─────────────────────────────────────────────────────────────────────────

/// What is known of the moment pointed at, or of the newest one.
fn tell(ui: &mut Ui, theme: &Theme, look: &Look, chart: &Chart, s: &Series, whole: View) {
    let moment = look.pointed.unwrap_or(whole.to as i64 - 1);
    let money = |n: f64| (chart.money)(&candles::written_out(n));
    let is = s.at(moment);
    let when = match is {
        At::Price(at, _) => {
            let local = at + (chart.offset)(at);
            tf("chart.day_time", &[("day", &day(local)), ("time", &clock(local))])
        }
        _ => {
            let slot = moment.div_euclid(s.step) * s.step;
            stretch_words(slot.max(whole.from as i64), (slot + s.step).min(whole.to as i64), chart.offset)
        }
    };
    // As high as the longest of its texts, so that the chart under it stays where it is while somebody points at it.
    let lines = if ui.available_width() < 600.0 { 3.0 } else { 2.0 };
    let row = ui.text_style_height(&egui::TextStyle::Body).max(theme.font_size_small * 1.3) + ui.spacing().item_spacing.y;
    ui.scope(|ui| {
        ui.set_min_height(lines * row);
        ui.label(RichText::new(when).size(theme.font_size_small).strong().color(theme.text_primary()));
        ui.horizontal_wrapped(|ui| {
            // A word and its figure in one piece: the edge of a phone does not part them.
            let say = |ui: &mut Ui, key: &str, words: String| {
                let font = FontId::proportional(theme.font_size_small);
                let mut job = egui::text::LayoutJob::default();
                job.append(&format!("{} ", t_dyn(&format!("chart.{key}"))), 0.0, egui::TextFormat::simple(font.clone(), theme.text_muted()));
                job.append(&words, 0.0, egui::TextFormat::simple(font, theme.text_primary()));
                ui.add(egui::Label::new(job).extend());
                ui.add_space(theme.spacing_xs);
            };
            match is {
                At::Candle(c) => {
                    for (key, n) in [("first", c.open), ("most", c.high), ("least", c.low), ("end", c.close)] {
                        say(ui, key, money(n));
                    }
                    say(ui, "traded", c.traded.map_or_else(|| t("chart.not_known").to_string(), money));
                }
                At::Price(_, price) => {
                    say(ui, "price_then", money(price));
                    small(ui, theme, t("chart.looked_up"));
                }
                At::Quiet(price) => small(ui, theme, &tf("chart.quiet", &[("price", &money(price))])),
                At::Nothing => small(ui, theme, t("chart.nothing")),
            }
        });
    });
}

// ── The picture ─────────────────────────────────────────────────────────────────────────────────

/// Slanting lines over a stretch nothing is known of.
fn hatch(painter: &egui::Painter, rect: Rect, color: Color32) {
    let inside = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    let mut x = rect.min.x - rect.height();
    while x < rect.max.x {
        inside.line_segment([Pos2::new(x, rect.max.y), Pos2::new(x + rect.height(), rect.min.y)], Stroke::new(1.0, color));
        x += 10.0;
    }
}

/// A candle's body, or a bar of what was traded: hollow where the price ended higher.
fn body(painter: &egui::Painter, rect: Rect, hollow: bool, color: Color32, ground: Color32) {
    if hollow {
        painter.rect_filled(rect, 0.0, ground);
        painter.rect_stroke(rect, 0.0, Stroke::new(1.0, color), StrokeKind::Inside);
    } else {
        painter.rect_filled(rect, 0.0, color);
    }
}

#[allow(clippy::too_many_arguments)]
fn plot(ui: &mut Ui, theme: &Theme, id: &str, look: &mut Look, chart: &Chart, s: &Series, whole: View, least: f64) {
    let font = FontId::proportional(theme.font_size_small);
    let width = |ui: &Ui, words: &str| ui.fonts_mut(|f| f.layout_no_wrap(words.to_string(), font.clone(), Color32::WHITE).size().x);
    let row = ui.fonts_mut(|f| f.row_height(&font));
    let gap = theme.font_size_small;
    let view = look.view.unwrap_or(whole);
    let (from, to) = (view.from, view.to);
    let full = ui.available_width();
    let high = (full * 0.4).clamp(210.0, 340.0).round();
    let low = (high * 0.24).round();

    let in_view: Vec<Candle> = s.candles.iter().filter(|c| (c.at + s.step) as f64 > from && (c.at as f64) < to).copied().collect();
    let runs = s.line();
    let inside = |m: i64| from <= m as f64 && m as f64 <= to;

    // The range of the prices, with a little room over and under.
    let mut prices: Vec<f64> = runs.iter().flatten().filter(|p| inside(p.0)).map(|p| p.1).collect();
    if !look.line {
        prices.extend(in_view.iter().flat_map(|c| [c.high, c.low]));
    }
    let newest = s.last().unwrap_or_default();
    if prices.is_empty() {
        prices.push(newest);
    }
    let (bottom, top) = prices.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(*p), b.max(*p)));
    let room = [(top - bottom) * 0.07, top * 0.05, 1.0].into_iter().find(|r| *r > 0.0).unwrap_or(1.0);
    let (bottom, top) = ((bottom - room).max(0.0), top + room);
    let (marks, places) = candles::price_marks(bottom, top, (high / (row * 2.2)) as usize);
    let words: Vec<String> = marks.iter().map(|m| (chart.money)(&candles::written_to(*m, places))).collect();
    let shown = bottom <= newest && newest <= top;
    let newest_words = (chart.money)(&candles::written_out(newest));
    let most = in_view.iter().filter_map(|c| c.traded).fold(0.0, f64::max);
    let most_words = if most > 0.0 { (chart.money)(&candles::written_out(most)) } else { String::new() };
    let axis = words.iter().chain([&newest_words, &most_words]).map(|w| width(ui, w)).fold(0.0, f32::max).ceil() + gap;

    // The places of it all: the prices, the bars under them, the words of the time.
    let (rect, _) = ui.allocate_exact_size(Vec2::new(full, row / 2.0 + high + row * 0.8 + low + row * 1.5), Sense::hover());
    let (left, right) = (rect.min.x + axis, rect.max.x - 1.0);
    let top_y = (rect.min.y + row / 2.0).round();
    let bottom_y = top_y + high;
    let bars_y = bottom_y + (row * 0.8).round();
    let end_y = bars_y + low;
    let area = Rect::from_min_max(Pos2::new(left, top_y), Pos2::new(right, end_y));
    let x_of = |m: f64| left + ((m - from) / (to - from)) as f32 * (right - left);
    let y_of = |p: f64| bottom_y - ((p - bottom) / (top - bottom)) as f32 * high;
    let moment_at = |x: f32| from + f64::from(((x - left) / (right - left)).clamp(0.0, 1.0)) * (to - from);

    // A focus of its own for the arrow keys; the drag is its own unless a finger goes up or down, which is the page's.
    let response = ui.interact(area, ui.scope_id().with((id, "candles")), Sense::click_and_drag());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, chart.label));
    handle(ui, look, &response, view, whole, least, s.step, &moment_at);
    if !ui.is_rect_visible(rect) {
        return;
    }

    let painter = ui.painter_at(rect.expand(2.0));
    let only = painter.with_clip_rect(area.expand(1.0).intersect(painter.clip_rect()));
    let (color, ground) = (theme.chart_colors()[0], theme.bg_card());
    let across = Stroke::new(1.0, theme.text_muted().gamma_multiply(0.22));
    let unread = theme.text_muted().gamma_multiply(0.35);

    // What is not known, first, so that nothing hides behind it.
    for (a, b) in s.unknown(from as i64, to.ceil() as i64) {
        let gone = Rect::from_min_max(Pos2::new(x_of(a as f64).max(left), top_y), Pos2::new(x_of(b as f64).min(right), end_y));
        hatch(&only, gone, unread);
        let note = t("chart.key_unknown");
        let wide = width(ui, note);
        if gone.width() > wide + gap {
            let at = Pos2::new(gone.center().x, top_y + high / 2.0);
            only.rect_filled(Rect::from_center_size(at, Vec2::new(wide + gap, row)), 0.0, ground);
            only.text(at, Align2::CENTER_CENTER, note, font.clone(), theme.text_muted());
        }
    }
    for (m, said) in marks.iter().zip(&words) {
        let y = y_of(*m);
        painter.line_segment([Pos2::new(left, y), Pos2::new(right, y)], across);
        if !shown || (y - y_of(newest)).abs() > row {
            painter.text(Pos2::new(left - gap / 2.0, y), Align2::RIGHT_CENTER, said, font.clone(), theme.text_muted());
        }
    }
    let mut clear = left - gap;
    let fit = (((right - left) / (gap * 4.5)) as usize).max(2);
    for (m, mark) in candles::time_marks(from.ceil() as i64, to.floor() as i64, fit, chart.offset) {
        let said = mark_words(m + (chart.offset)(m), mark);
        let (x, half) = (x_of(m as f64), width(ui, &said) / 2.0);
        painter.line_segment([Pos2::new(x, top_y), Pos2::new(x, end_y)], across);
        let at = x.min(rect.max.x - half);
        if at - half < clear {
            continue;
        }
        let ink = if mark == Mark::Clock { theme.text_muted() } else { theme.text_primary() };
        painter.text(Pos2::new(at, end_y + row * 0.8), Align2::CENTER_CENTER, said, font.clone(), ink);
        clear = at + half + gap * 0.6;
    }

    if look.line {
        for run in &runs {
            only.add(Shape::line(run.iter().map(|p| Pos2::new(x_of(p.0 as f64), y_of(p.1))).collect(), Stroke::new(2.0, color)));
        }
    } else {
        // The single prices looked up for the time before: a thin line, and a dot for each where there is room for them or where
        // it stands alone.
        let before: Vec<(i64, f64)> = s.prices.iter().filter(|p| inside(p.0) && !s.known.iter().any(|k| k.0 <= p.0 && p.0 < k.1)).copied().collect();
        let at = |p: &(i64, f64)| Pos2::new(x_of(p.0 as f64), y_of(p.1));
        for w in before.windows(2).filter(|w| w[1].0 - w[0].0 <= s.apart) {
            only.line_segment([at(&w[0]), at(&w[1])], Stroke::new(1.0, color));
        }
        let joined = |n: usize| n > 0 && before.get(n).is_some_and(|p| p.0 - before[n - 1].0 <= s.apart);
        let room = before.len() < 2 || (at(&before[before.len() - 1]).x - at(&before[0]).x) / (before.len() - 1) as f32 >= DOTS;
        for (n, p) in before.iter().enumerate() {
            if room || !(joined(n) || joined(n + 1)) {
                only.circle_filled(at(p), 2.5, color);
            }
        }
    }
    let wide = x_of(from + s.step as f64) - left;
    let across_body = (wide * 0.72).min(wide - 1.5).max(1.0);
    for c in &in_view {
        let mid = x_of(c.at as f64 + s.step as f64 / 2.0);
        let (x0, x1) = ((mid - across_body / 2.0).max(left), (mid + across_body / 2.0).min(right));
        if x1 <= x0 {
            continue;
        }
        let up = c.close >= c.open;
        if !look.line {
            let (y0, y1) = (y_of(c.open.max(c.close)), y_of(c.open.min(c.close)));
            if left < mid && mid < right {
                painter.line_segment([Pos2::new(mid, y_of(c.high)), Pos2::new(mid, y0)], Stroke::new(1.0, color));
                painter.line_segment([Pos2::new(mid, y1), Pos2::new(mid, y_of(c.low))], Stroke::new(1.0, color));
            }
            body(&painter, Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1.max(y0 + 1.0))), up, color, ground);
        }
        if let Some(traded) = c.traded.filter(|n| *n > 0.0 && most > 0.0) {
            let bar = Rect::from_min_max(Pos2::new(x0, end_y - (traded / most) as f32 * low), Pos2::new(x1, end_y));
            body(&painter, bar, up && !look.line, color.gamma_multiply(0.6), ground);
        }
    }
    painter.line_segment([Pos2::new(left, end_y), Pos2::new(right, end_y)], across);
    painter.text(Pos2::new(left + 4.0, bars_y - row * 0.15), Align2::LEFT_CENTER, t("chart.traded"), font.clone(), theme.text_muted());
    painter.text(Pos2::new(left - gap / 2.0, bars_y + row * 0.3), Align2::RIGHT_CENTER, most_words, font.clone(), theme.text_muted());
    if shown {
        let y = y_of(newest);
        painter.extend(Shape::dashed_line(&[Pos2::new(left, y), Pos2::new(right, y)], Stroke::new(1.0, theme.text_primary()), 2.0, 4.0));
        painter.text(Pos2::new(left - gap / 2.0, y), Align2::RIGHT_CENTER, newest_words, font.clone(), theme.text_primary());
    }

    if let Some(m) = look.pointed.filter(|m| inside(*m)) {
        let slot = (m.div_euclid(s.step) * s.step) as f64 + s.step as f64 / 2.0;
        let (x, price) = match s.at(m) {
            At::Candle(c) => (x_of(slot), Some(c.close)),
            At::Quiet(price) => (x_of(slot), Some(price)),
            At::Price(at, price) => (x_of(at as f64), Some(price)),
            At::Nothing => (x_of(slot), None),
        };
        only.line_segment([Pos2::new(x, top_y), Pos2::new(x, end_y)], Stroke::new(1.0, theme.text_secondary()));
        if let Some(price) = price {
            only.circle(Pos2::new(x, y_of(price)), 4.0, color, Stroke::new(1.0, ground));
        }
    }
    if response.has_focus() {
        painter.rect_stroke(area, theme.border_radius, Stroke::new(2.0, theme.border_focus()), StrokeKind::Outside);
    }
    response.hint("chart.keys_hint");
}

/// What a mouse, a finger and the keys do.
#[allow(clippy::too_many_arguments)]
fn handle(ui: &Ui, look: &mut Look, response: &egui::Response, view: View, whole: View, least: f64, step: i64, moment_at: &dyn Fn(f32) -> f64) {
    let before = (look.view, look.pointed);
    let (touch, zoom, moving) = ui.input(|i| (i.any_touches(), i.zoom_delta(), i.pointer.delta() != Vec2::ZERO));
    let long = view.to - view.from;
    let read = |p: Pos2| (moment_at(p.x) as i64).min(whole.to as i64 - 1);
    if response.is_pointer_button_down_on() || response.dragged() {
        if let Some(at) = response.interact_pointer_pos() {
            match look.drag {
                None => look.drag = Some((at, view, Whose::Open)),
                Some((_, _, Whose::Page)) => {}
                Some((began, then, whose)) => {
                    let by = at - began;
                    if whose == Whose::Open && touch && by.y.abs() > 4.0 && by.y.abs() > by.x.abs() {
                        ui.ctx().stop_dragging();
                        look.drag = Some((began, then, Whose::Page));
                    } else if whose == Whose::Chart || by.x.abs() > 4.0 {
                        look.drag = Some((began, then, Whose::Chart));
                        let seconds = f64::from(by.x / response.rect.width()) * long;
                        look.view = Some(then.moved(-seconds, whole));
                    }
                }
            }
        }
    } else {
        look.drag = None;
    }
    if response.clicked() {
        response.request_focus();
        look.pointed = response.interact_pointer_pos().map(read);
    } else if !touch && look.drag.is_none() {
        // A mouse that rests leaves the arrow keys their say; one that leaves goes back to the newest.
        match response.hover_pos() {
            Some(p) if moving => (look.pointed, look.over) = (Some(read(p)), true),
            None if look.over => (look.pointed, look.over) = (None, false),
            _ => {}
        }
    }
    if (zoom - 1.0).abs() > 0.001 && response.contains_pointer() {
        let at = response.hover_pos().or(response.interact_pointer_pos()).map_or(view.to, |p| moment_at(p.x));
        look.view = Some(view.zoomed(at, 1.0 / f64::from(zoom), whole, least));
    }
    if response.has_focus() {
        // The arrows are the chart's while it has the focus, not a way to the next control.
        ui.memory_mut(|m| m.set_focus_lock_filter(response.id, egui::EventFilter { horizontal_arrows: true, ..Default::default() }));
        let (back, on, closer, further) = ui.input(|i| {
            (i.key_pressed(Key::ArrowLeft), i.key_pressed(Key::ArrowRight), i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals), i.key_pressed(Key::Minus))
        });
        if back != on {
            let newest = whole.to as i64 - 1;
            let moment = (look.pointed.unwrap_or(newest) + if on { step } else { -step }).clamp(whole.from as i64, newest);
            let m = moment as f64;
            if m < view.from || m >= view.to {
                look.view = Some(view.moved(if m < view.from { m - view.from } else { m - view.to + step as f64 }, whole));
            }
            look.pointed = Some(moment);
        }
        if closer != further {
            let at = look.pointed.map_or(view.to, |m| m as f64);
            look.view = Some(view.zoomed(at, if closer { 0.5 } else { 2.0 }, whole, least));
        }
    }
    if (look.view, look.pointed) != before {
        ui.ctx().request_repaint();
    }
}

// ── Under it: what the signs mean, and closer and further ───────────────────────────────────────

fn foot(ui: &mut Ui, theme: &Theme, look: &mut Look, s: &Series, whole: View, step: i64) {
    let view = look.view.unwrap_or(whole);
    let (color, ground) = (theme.chart_colors()[0], theme.bg_card());
    ui.horizontal_wrapped(|ui| {
        let mut key = |words: &str, draw: &dyn Fn(&egui::Painter, Rect)| {
            // The sign and its words in one piece.
            let said = ui.painter().layout_no_wrap(words.to_string(), FontId::proportional(theme.font_size_small), theme.text_muted());
            let size = Vec2::new(14.0 + theme.spacing_xs + said.size().x + theme.spacing_sm, said.size().y.max(14.0));
            let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words));
            let sign = Rect::from_center_size(Pos2::new(rect.min.x + 7.0, rect.center().y), Vec2::splat(14.0));
            draw(&ui.painter_at(sign), sign);
            ui.painter().galley(Pos2::new(sign.max.x + theme.spacing_xs, rect.center().y - said.size().y / 2.0), said, theme.text_muted());
        };
        let candle = |hollow: bool| {
            move |painter: &egui::Painter, rect: Rect| {
                let x = rect.center().x;
                painter.line_segment([Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)], Stroke::new(1.0, color));
                body(painter, Rect::from_center_size(rect.center(), Vec2::new(7.0, 8.0)), hollow, color, ground);
            }
        };
        if !look.line {
            key(t("chart.key_up"), &candle(true));
            key(t("chart.key_down"), &candle(false));
        }
        if !s.unknown(view.from as i64, view.to.ceil() as i64).is_empty() {
            key(t("chart.key_unknown"), &|painter, rect| hatch(painter, rect, theme.text_muted().gamma_multiply(0.6)));
        }
        key(t("chart.key_last"), &|painter, rect| {
            painter.extend(Shape::dashed_line(&[rect.left_center(), rect.right_center()], Stroke::new(1.0, theme.text_primary()), 2.0, 4.0));
        });
    });
    // A row of their own: a phone's edge would part them.
    ui.horizontal(|ui| {
        let (long, all, least) = (view.to - view.from, whole.to - whole.from, step as f64 * CLOSEST);
        let at = look.pointed.map_or(view.to, |m| m as f64);
        if Button::secondary(t("chart.closer")).hint("chart.closer_hint").disabled(long <= least * 1.001).show(ui, theme) {
            look.view = Some(view.zoomed(at, 0.5, whole, least));
        }
        if Button::secondary(t("chart.further")).hint("chart.further_hint").disabled(long >= all * 0.999).show(ui, theme) {
            look.view = Some(view.zoomed(at, 2.0, whole, least));
        }
        if Button::secondary(t("chart.whole")).hint("chart.whole_hint").disabled(long >= all * 0.999).show(ui, theme) {
            look.view = Some(whole);
        }
    });
    if !look.line && s.step > step {
        small(ui, theme, &tf("chart.wide", &[("wide", &long_words(s.step)), ("step", &long_words(step))]));
    }
}

#[cfg(test)]
#[path = "candle_chart_tests.rs"]
mod tests;
